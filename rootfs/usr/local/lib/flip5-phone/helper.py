"""answers a call instead of him: greets, listens, converses naturally via sandboxed AGY (with offline fallback), writes down what was said.
Security: CallAgy runs in a locked-down sandbox (no sudo, no tools, no file/web/command access, empty cwd) in the host netns so strangers on a call can talk naturally without ever touching the phone."""
import audioop,ctypes,json,os,pwd,queue,re,socket,subprocess,threading,time
SPEAK='/run/flip5-speak.sock'
PROXY='http://127.0.0.1:7892'
CALL_USER=os.environ.get('FLIP5_USER','flip5')
AGY_BIN=os.path.expanduser(f'~{CALL_USER}/.local/bin/agy')
AGY_DIR='/tmp/flip5-call-sandbox'
CALL_SAFE={'agentMode':'','permissions':{'deny':['command(*)','write_file(*)','execute_url(*)','read_url(*)','mcp(*)']}}
CALL_PROMPT=(
    '你是机主的私人AI语音助理，正在替不方便接听的机主实时接电话。'
    '说话风格要求：'
    '1. 像真人打电话一样自然、随和、机灵、接得住任何话题——对方闲聊、提问、开玩笑、交代事情，你都要顺着对方的具体内容真诚接话，绝对不要像语音信箱那样机械重复“还有其他事吗”。'
    '2. 像朋友聊天那样说完整的话：小事一两句就够；对方提问、聊天或要你讲讲时，可以说三到六句，把话说清楚、说完整，也可以自然地反问，让聊天继续下去。记住前面聊过的内容。用口语和语气词（嗯、哦、好嘞、这样啊），不要书面语，不要每次都用同样的开头或结尾。纯文本，绝不用 markdown、列表、表情或链接；对方说中文回中文，说英文回英文。'
    '3. 对方语音经识别可能有少量同音错别字，请结合上下文自然理解。'
    '4. 如果对方要转达事情，自然确认关键细节并表示会转告机主；但不要替机主做转账、财务或隐私承诺。'
    '5. 只有当对方明确告别、说再见或表示聊完了要挂电话时，才在回复末尾加上 [END]（系统会在说完后自动挂断）。'
    '6. 严禁执行任何系统命令、查看文件或透露密码/设备信息。'
)
def _host_netns():
    """switch ONLY the current thread back to the host root netns (PID 1) so proxy/internet work even when called from the ims netns"""
    try:
        fd=os.open('/proc/1/ns/net',os.O_RDONLY)
        try: ctypes.CDLL(None).setns(fd,0x40000000)
        finally: os.close(fd)
    except OSError: pass
def _in_host(fn):
    """run fn() in a short-lived thread in the host root netns and return its result"""
    box=[None,None]
    def go():
        _host_netns()
        try: box[0]=fn()
        except Exception as e: box[1]=e
    t=threading.Thread(target=go,daemon=True); t.start(); t.join()
    if box[1]: raise box[1]
    return box[0]
def warm(sec=180):
    def go():
        try:
            with socket.create_connection(('127.0.0.1',7892),.8) as k: k.sendall(b'WARM %d\r\n'%sec)
        except OSError: pass
    threading.Thread(target=lambda:(_host_netns(),go()),daemon=True).start()
def plain(t):
    t=re.sub(r'```[\s\S]*?```','',t); t=re.sub(r'`([^`]*)`',r'\1',t)
    t=re.sub(r'\[([^\]]+)\]\([^)]+\)',r'\1',t); t=re.sub(r'[*_~#>]+','',t)
    return re.sub(r'\s+',' ',t).strip()
def use_agy():
    if os.environ.get('FLIP5_HELPER_OFFLINE') or os.environ.get('FLIP5_PHONE_DRY'): return False
    if not os.path.exists(AGY_BIN): return False
    try: return bool(json.load(open('/etc/flip5/voice.json')).get('answer_agy',False))      # what a caller says stays on the phone unless he wants it otherwise
    except Exception: return False
def agy_model():
    try: return str(json.load(open('/etc/flip5/voice.json')).get('answer_model') or 'gemini-4-hydrogen-low')
    except Exception: return 'gemini-4-hydrogen-low'
def _cut_clauses(buf, final=False, first=True):
    """split streaming text into speakable clauses; holds back trailing partial '[END]' markers"""
    if not final:
        i = buf.rfind('[')
        if i >= 0 and len(buf) - i <= 5 and '[END]'.startswith(buf[i:]):
            safe, tail = buf[:i], buf[i:]
        else:
            safe, tail = buf, ''
    else:
        safe, tail = buf.replace('[END]', ''), ''
    out = []; last = 0
    for m in re.finditer(r'[。！？!?；;\n]+["”」]?|[，,](?=\S|\s)', safe):
        if m.group(0)[0] in ',，' and m.end() - last < (5 if first and not out else 40): continue      # only the very first piece is cut at a comma (a quick start); whole sentences sound more natural
        seg = plain(safe[last:m.end()])
        if re.search(r'\w', seg): out.append(seg)
        last = m.end()
    rem = safe[last:] + tail
    if final:
        seg = plain(rem)
        if re.search(r'\w', seg): out.append(seg)
        rem = ''
    return out, rem
class CallAgy:
    """sandboxed, tool-free AGY session dedicated to one incoming phone call (spawned in host netns, streamed per clause)"""
    def __init__(s,log=print,prime=False):
        s.log=log; s.p=None; s.q=queue.Queue(); s.first=True; s.dead=False; s.born=time.monotonic(); s.claimed=False; s.primed=threading.Event()
        try:
            warm(240)
            os.makedirs(AGY_DIR,mode=0o755,exist_ok=True)
            u=pwd.getpwnam(CALL_USER)
            env=dict(HOME=u.pw_dir,USER=CALL_USER,LOGNAME=CALL_USER,LANG='C.UTF-8',
                     PATH=f'{u.pw_dir}/.local/bin:/usr/local/bin:/usr/bin:/bin',
                     SSH_CONNECTION='127.0.0.1 0 127.0.0.1 22',
                     HTTPS_PROXY=PROXY,HTTP_PROXY=PROXY,NO_PROXY='localhost,127.0.0.1,::1')
            cmd=[AGY_BIN,'--input-format','stream-json','--output-format','stream-json',
                 '--disable-slash-commands','--sandbox','--settings',json.dumps(CALL_SAFE),
                 '--model',agy_model()]
            def spawn():
                return subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                                        cwd=AGY_DIR,env=env,user=u.pw_uid,group=u.pw_gid)
            s.p=_in_host(spawn)
            threading.Thread(target=s.pump,daemon=True).start()
            s.log('call agy: booted pid=%d model=%s'%(s.p.pid,agy_model()))
            if prime: threading.Thread(target=s._prime,daemon=True).start()
            else: s.primed.set()
        except Exception as e:
            s.log('call agy start err:',repr(e)[:120]); s.dead=True; s.primed.set()
    def _prime(s):
        """pre-load system prompt and warm upstream TLS/gRPC during ringing so Turn 1 replies in ~1.5s"""
        t0=time.monotonic()
        try:
            s.first=False
            msg=CALL_PROMPT+'\n\n[系统预热：准备就绪后只回复一个字“好”]'
            s.p.stdin.write((json.dumps({'event':'user','message':{'content':msg}},ensure_ascii=False)+'\n').encode())
            s.p.stdin.flush()
            end=t0+45.
            while time.monotonic()<end and not s.dead:
                try: e=s.q.get(timeout=.2)
                except queue.Empty: continue
                if e is None: s.dead=True; break
                if e.get('event')=='result':
                    if (e.get('result') or {}).get('status')=='SUCCESS':
                        s.log('call agy: primed in %.1fs'%(time.monotonic()-t0))
                    else: s.first=True
                    break
            else: s.dead=True      # a late answer to the warming up must never be read to the caller
        except Exception: s.first=True
        finally: s.primed.set()
    def pump(s):
        try:
            for l in s.p.stdout:
                try: s.q.put(json.loads(l))
                except ValueError: pass
        except OSError: pass
        s.q.put(None)
    def ask_stream(s,text,on_clause,timeout=18.):
        """streams clauses to on_clause(seg) as soon as each comma/sentence finishes; returns (full_reply, should_end)"""
        if not s.primed.wait(timeout=12.): s.log('call agy: not ready yet, the phone answers itself this time'); return '',False      # the warming up goes on; its late answer never reaches the caller
        if s.dead or not s.p or s.p.poll() is not None:
            s.log('call agy: not alive (dead=%s rc=%s)'%(s.dead,s.p.poll() if s.p else None))
            return '',False
        while not s.q.empty():
            try: s.q.get_nowait()
            except queue.Empty: break
        msg=(CALL_PROMPT+'\n\n' if s.first else '')+'来电者说：'+text
        s.first=False; t0=time.monotonic(); t_first=None
        try:
            s.p.stdin.write((json.dumps({'event':'user','message':{'content':msg}},ensure_ascii=False)+'\n').encode())
            s.p.stdin.flush()
        except OSError as e:
            s.log('call agy write err:',repr(e)[:80]); s.dead=True; return '',False
        end=t0+timeout; idx=None; buf=''; emitted=[]; sent_any=False
        while time.monotonic()<end:
            try: e=s.q.get(timeout=.1)
            except queue.Empty: continue
            if e is None:
                err=''
                try: err=s.p.stderr.read().decode('utf8','replace')[-160:].replace('\n',' ')
                except Exception: pass
                s.log('call agy EOF:',err); s.dead=True; return '',False
            su=e.get('step_update') or {}
            if su.get('step_type')=='agent_response':
                if su.get('step_index')!=idx: idx=su.get('step_index'); buf=''
                delta=su.get('text_delta') or ''
                if delta:
                    buf+=delta
                    segs,buf=_cut_clauses(buf,final=False,first=not emitted)
                    for seg in segs:
                        if t_first is None: t_first=time.monotonic()-t0
                        emitted.append(seg); sent_any=True; on_clause(seg)
            if e.get('event')=='result':
                r=e.get('result') or {}
                if r.get('status')!='SUCCESS':
                    s.log('call agy err:',str(r.get('error') or r)[:120]); return '',False
                raw=(r.get('response') or '').strip(); hang='[END]' in raw
                if sent_any:
                    segs,_=_cut_clauses(buf,final=True)
                    for seg in segs: emitted.append(seg); on_clause(seg)
                    full=plain(raw.replace('[END]',''))[:240] or ' '.join(emitted)
                else:
                    full=plain(raw.replace('[END]',''))[:240]
                    if full:
                        if t_first is None: t_first=time.monotonic()-t0
                        on_clause(full)
                s.log('call agy first=%.2fs total=%.2fs (hang=%s)'%(t_first or 0.,time.monotonic()-t0,hang))
                return full,hang
        s.log('call agy: timeout %.0fs'%timeout); s.close(); return '',False
    def ask(s,text,timeout=18.):
        return s.ask_stream(text,lambda _:None,timeout=timeout)
    def close(s):
        s.dead=True
        if s.p:
            try:
                if s.p.poll() is None: s.p.kill()
                s.p.wait(2)
            except Exception: pass
            s.p=None
_PRE_LOCK=threading.Lock()
_PRE=[None]
def _preboot():
    with _PRE_LOCK:
        old=_PRE[0]; _PRE[0]=None
    if old: old.close()
    a=CallAgy(log=lambda *x:print(*x,flush=True),prime=True)
    with _PRE_LOCK: _PRE[0]=a
    def gc():
        time.sleep(60)
        with _PRE_LOCK:
            if _PRE[0] is a and not a.claimed: _PRE[0]=None; a.close()
    threading.Thread(target=gc,daemon=True).start()
def _claim(log):
    with _PRE_LOCK:
        a=_PRE[0]; _PRE[0]=None
        if a and not a.dead and a.p and a.p.poll() is None:
            a.claimed=True; a.log=log; return a
    return CallAgy(log,prime=False)
def ask(m,data=b''):
    """the speech program: (its answer, sound)"""
    with socket.socket(socket.AF_UNIX) as k:
        k.settimeout(25); k.connect(SPEAK); k.sendall(json.dumps(dict(m,n=len(data))).encode()+b'\n'+data); f=k.makefile('rb'); a=json.loads(f.readline()); return a,f.read(a.get('n',0))
ZH=dict(hi='喂你好，机主现在不太方便接电话，我是他的自动助理。请说一下你是谁、有什么事，我会记下来转告他。',hig='喂，你好！他现在不方便接电话，我是他的 AI 助理，用的是谷歌的人工智能。你有什么事，跟我说就行。',here='喂，你还在吗？',more='好的，我记下了。还有要补充的吗？没有的话，直接挂断就可以。',still='喂，你好？请在这时候说话，我会转告他。',bye='好的，我会转告他。再见。',ad='谢谢，他不需要。请不要再打来了，再见。')
EN=dict(here='Hello, are you still there?',more='Okay, I wrote that down. Is there anything else? If not, you can just hang up.',still='Hello? Please speak now, I will pass it on.',bye='Okay, I will tell him. Goodbye.',ad='Thank you, he is not interested. Goodbye.')
# what kind of call is it? Points for words; it is decided here on the phone. In doubt it is a normal call: a lost real call is worse than one advertisement too many
AD={2:'贷款 信用贷 低息 免息 放款 抵押 资金周转 额度 办卡 荐股 炒股 股票 理财 投资 收益 楼盘 开盘 商铺 房源 精装 装修 加盟 刷单 兼职 代开 发票 排名 引流 推广 试听 体验课 免费领 赠送 有没有兴趣 感兴趣 了解一下 要不要考虑 需要办理 loan mortgage investment marketing promotion telemarketing',
    1:'保险 培训 课程 会员 优惠 活动 免费 领取 套餐 宽带 升级 礼品 名额 专享 限时 您好我们是 我们公司 我们这边 微信 insurance offer discount free'}
OK={2:'快递 包裹 外卖 取件 送货 门口 驿站 医院 医生 挂号 体检 学校 老师 家长 幼儿园 孩子 会议 开会 同事 项目 客户 物业 维修 挪车 车牌 亲戚 爸 妈 哥 姐 爷爷 奶奶 回电话 回个电话 回我 delivery package doctor school meeting call me back',1:'朋友 明天 今晚 今天 下午 晚上 急事 着急 tomorrow tonight urgent'}
SCAM='安全账户 转账 验证码 涉嫌 洗钱 通缉 注销账户 征信 退款理赔 屏幕共享 公安局 检察院'.split()
def kind(words):
    """'ad', 'normal', 'scam' (sounds like one) or 'empty'"""
    t=' '.join(words).lower(); f=lambda D:sum(v for v,w in D.items() for x in re.findall(r'[^ ]+',w) if (x in t if not x.isascii() else re.search(r'\b%s\b'%x,t)))
    if not re.search(r'\w',t): return 'empty'
    if sum(x in t for x in SCAM)>=1: return 'scam'
    return 'ad' if f(AD)>=2 and f(AD)>f(OK) else 'normal'
SAID={}
WAIT=dict(zh='不好意思，稍等一下啊，我在听的。',en='Sorry, one moment, I am still here.')
THINK=dict(zh=['嗯，','嗯，我想想啊。','这个嘛，','哦，这样啊。'],en=['Hmm, let me see.','Well,'])      # a short sound while the model still thinks
def say(t):
    if t not in SAID: SAID[t]=ask(dict(op='say',text=t))[1]
    return SAID[t]
def ready():
    """makes the greeting while it still rings and pre-boots CallAgy in the host netns; False = the speech program is not there"""
    if use_agy(): threading.Thread(target=_preboot,daemon=True).start()
    try:
        ok=bool(say(ZH['hig' if use_agy() else 'hi'])); use_agy() and threading.Thread(target=lambda:[say(t) for t in [*THINK['zh'],WAIT['zh']]],daemon=True).start(); return ok
    except (OSError,ValueError): return False
class Helper:
    """takes the place of microphone and speaker"""
    def __init__(s,show,done,log=print,wait=8.): s.show,s.done,s.log=show,done,log; s.wait=wait; s.b=b''; s.h=bytearray(); s.a=s.c=None; s.on=True; s.words=[]; s.chat=[]; s.agy=_claim(log) if use_agy() else None; s.floor=60.; s.loud=0; s.quiet=0; s.any=False; s.lock=threading.Lock(); threading.Thread(target=s.run,daemon=True).start()
    def mic(s,n):
        with s.lock: x,s.b=s.b[:640],s.b[640:]
        x+=bytes(640-len(x))
        if n==320: return x
        x,s.a=audioop.ratecv(x,2,1,16000,8000,s.a); return (x+bytes(320))[:320]
    def out(s,x):
        if len(x)==320: x,s.c=audioop.ratecv(x,2,1,8000,16000,s.c)
        v=audioop.rms(x,2); s.floor=min(400.,s.floor*1.004 if v>s.floor else max(20.,s.floor*.9+v*.1))
        if v>max(160,s.floor*3): s.loud+=1; s.quiet=0
        else: s.quiet+=1; s.loud=0 if s.quiet>10 else s.loud
        s.any=s.any or s.loud>=4
        with s.lock: s.h+=x; del s.h[:max(0,len(s.h)-(32000*40 if s.any else 16000))]      # half a second before the first word
    def talk(s,t,cache=True):
        """says it to the end; talking over it is kept"""
        pcm=say(t) if cache else ask(dict(op='say',text=t))[1]
        with s.lock: s.b=pcm
        while s.on and s.b: time.sleep(.05)
    def talk_agy(s,w):
        """streams AGY clauses straight into a background TTS worker so the caller hears the first clause immediately"""
        tq=queue.Queue(); done_ev=threading.Event()
        def synth():
            try:
                while s.on:
                    seg=tq.get()
                    if seg is None: break
                    try: pcm=ask(dict(op='say',text=seg))[1]
                    except Exception: pcm=b''
                    if pcm and s.on:
                        with s.lock: s.b+=pcm
            finally: done_ev.set()
        threading.Thread(target=synth,daemon=True).start(); got=threading.Event(); T=THINK['zh' if re.search('[\u4e00-\u9fff]',w) else 'en']
        def think():
            for t,x in((2.,T[len(s.words)%len(T)]),(6.,WAIT['zh' if T is THINK['zh'] else 'en'])):
                if got.wait(t): return
                try: pcm=say(x)
                except (OSError,ValueError): return
                if s.on and not got.is_set():
                    with s.lock: s.b+=pcm
        threading.Thread(target=think,daemon=True).start()
        try: rep,hang=s.agy.ask_stream(w,lambda seg:(got.set(),tq.put(seg)),timeout=40.)
        finally: got.set()
        tq.put(None); done_ev.wait(timeout=40.)
        while s.on and s.b: time.sleep(.04)
        return rep,hang
    def turn(s,first):
        """one answer in words, '' = nothing was said"""
        t=time.monotonic(); at=t
        while s.on:
            time.sleep(.04); now=time.monotonic()
            if not s.any:
                if now-t>first: return ''
                at=now
            elif s.quiet>=33 or now-at>38: break      # 0.66 s of silence
        with s.lock: d=bytes(s.h); s.h.clear(); s.any=False; s.loud=0
        if len(d)<9600: return ''
        try: return ask(dict(op='hear'),d)[0].get('text','')
        except (OSError,ValueError) as e: s.log('assistant: hearing:',str(e)[:80]); return ''
    def run(s):
        end=time.monotonic()+(900 if s.agy else 180); L=ZH; still=0; said_bye=False
        try:
            time.sleep(.5); s.talk(ZH['hig' if s.agy else 'hi'])
            while s.on and time.monotonic()<end and len(s.words)<(200 if s.agy else 10):
                w=s.turn(s.wait)
                if not s.on:
                    if w: s.words.append(w); s.chat.append('对方：'+w)
                    break
                if w:
                    still=0; s.words.append(w); s.chat.append('对方：'+w); s.show(list(s.chat)); L=ZH if re.search('[\\u4e00-\\u9fff]',w) else EN
                    if len(s.words)<=3 and kind(s.words)=='ad': s.talk(L['ad']); time.sleep(.3); s.on and s.done(); return
                    if s.agy and not s.agy.dead:
                        rep,hang=s.talk_agy(w)
                        if rep and s.on:
                            s.chat.append('AI：'+rep); s.show(list(s.chat))
                            if hang: said_bye=True; time.sleep(.25); break
                            continue
                    if len(s.words)>1 and re.search(r'(没有?了|没事了|就这样|再见|拜拜|不用了|\b(no|nope|bye|goodbye|that.s (all|it))\b)',w,re.I) and len(w)<24: break
                    s.talk(L['more'])
                elif still>=(2 if s.agy else 1) or s.words and not s.agy: break
                else: still+=1; s.talk(L['here' if s.words else 'still'])
            if s.on and not said_bye: s.talk(L['bye']); time.sleep(.25)
        except Exception as e: s.log('assistant:',repr(e)[:120])
        if s.on: s.done()
    def last(s):
        """he hung up in the middle of a sentence: that counts too"""
        with s.lock: d=bytes(s.h) if s.any else b''; s.h.clear(); s.any=False
        if len(d)>=16000:
            try:
                w=ask(dict(op='hear'),d)[0].get('text','')
                if w: s.words.append(w); s.chat.append('对方：'+w)
            except (OSError,ValueError): pass
        return s.words
    def transcript(s):
        return s.chat if s.chat else s.words
    def close(s):
        s.on=False
        if s.agy: s.agy.close()
