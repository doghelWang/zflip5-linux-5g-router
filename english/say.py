import json,subprocess,os,sherpa_onnx as so,numpy as np,time
M='kokoro-en-v0_19/'; t=so.OfflineTts(so.OfflineTtsConfig(model=so.OfflineTtsModelConfig(num_threads=2,kokoro=so.OfflineTtsKokoroModelConfig(model=M+'model.onnx',voices=M+'voices.bin',tokens=M+'tokens.txt',data_dir=M+'espeak-ng-data'))))
A=json.load(open('audio.json')); os.makedirs('out/a',exist_ok=True); b=time.time()
for k,(x,v) in A.items():
    f='out/a/%s.opus'%k
    if os.path.exists(f): continue
    g=t.generate(x,sid=1 if v=='a' else 5,speed=.92); y=np.asarray(g.samples); w=np.where(np.abs(y)>.01)[0]; y=y[max(0,w[0]-1200):w[-1]+3600]; y=y/np.abs(y).max()*.8
    subprocess.run(['ffmpeg','-v','error','-y','-f','f32le','-ar',str(g.sample_rate),'-ac','1','-i','-','-c:a','libopus','-b:a','40k',f],input=y.astype('<f4').tobytes(),check=True)
print('done',len(A),round(time.time()-b))
