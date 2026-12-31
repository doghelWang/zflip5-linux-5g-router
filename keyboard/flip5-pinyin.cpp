/* flip5-pinyin DIR: pinyin -> Chinese. libime (the engine of Fcitx 5) finds out which letters the finger meant,
 * Rime (github.com/rime/librime) with the words of rime-ice (github.com/iDvel/rime-ice, GPL-3.0) makes the Chinese of them. Works without a network; what it learns stays in DIR.
 * A tap can mean several letters (finger between two keys, or a key with three letters): the most likely readings are followed side by side.
 * stdin, one order a line:  k LETTER[:COST],LETTER:COST..  one tap; the first is the key that was hit; COST = -log10 of its probability
 *                           R ...  the last tap was meant to be this   b  delete one   s N  take suggestion N   r  leave the letters as typed   x  start new
 *                           n TEXT  words that may follow TEXT   l WORD  such a word was taken
 * stdout, one line of JSON for each: out = finished text, pre = what is being typed, c = suggestions, next = words that may follow */
#include <fcntl.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <unistd.h>
#include <sys/stat.h>
#include <libime/core/historybigram.h>
#include <libime/core/languagemodel.h>
#include <libime/core/userlanguagemodel.h>
#include <libime/pinyin/pinyincontext.h>
#include <rime_api.h>
#include <sys/file.h>
#include <algorithm>
#include <map>
#include <set>
#include <libime/pinyin/pinyindata.h>
#include <libime/pinyin/pinyindecoder.h>
#include <libime/pinyin/pinyindictionary.h>
#include <libime/pinyin/pinyinime.h>
#include <libime/pinyin/pinyinprediction.h>
using namespace libime; using std::string;
static string q(const string &s) { string o = "\""; char b[8]; for (unsigned char c : s) if (c == '"' || c == '\\') { o += '\\'; o += c; } else if (c < 32) { snprintf(b, 8, "\\u%04x", c); o += b; } else o += c; return o + "\""; }
static string list(const std::vector<string> &v) { string o = "["; for (auto &s : v) { if (o.size() > 1) o += ','; o += q(s); } return o + "]"; }
static std::set<string> SYL, PRE;		/* whole syllables, beginnings of syllables */
/* how unusual the reading is: beginnings of syllables in the middle count 1 each; < 0: no pinyin at all */
static float form(const string &s)
{
	std::vector<float> f(s.size() + 1, 1e9); f[0] = 0; int n = s.size(); if (n && s[0] == '\'') return -1;
	for (int i = 0; i < n; i++) { if (f[i] > 1e8) continue; if (s[i] == '\'') { f[i + 1] = std::min(f[i + 1], f[i]); continue; }
		for (int k = 1; k <= 6 && i + k <= n; k++) { string t = s.substr(i, k); bool end = i + k == n; if (SYL.count(t)) f[i + k] = std::min(f[i + k], f[i]); else if (PRE.count(t)) { bool ini = k == 1 || t == "zh" || t == "ch" || t == "sh"; if (end || ini) f[i + k] = std::min(f[i + k], f[i] + (end ? .25f : 1.f)); } else break; } }
	return f[n] > 1e8 ? -1 : f[n];
}
typedef std::vector<std::pair<char, float>> Tap;
struct Read { std::unique_ptr<PinyinContext> x; string s; float cost = 0, score = -1e9; };
struct Pick { string t; int r, i; };
#ifndef RD
#define RD "/usr/local/share/flip5-rime"
#endif
static RimeApi *rm; static RimeSessionId SS[4];		/* the last one: nine keys */
typedef std::vector<std::pair<string, size_t>> Took;		/* words taken already: text, letters up to there */
static bool rtake(RimeSessionId z, const string &t) { RimeCandidateListIterator it{}; int k = 0, hit = -1; if (rm->candidate_list_begin(z, &it)) { while (hit < 0 && k < 200 && rm->candidate_list_next(&it)) { if (t == it.candidate.text) hit = k; k++; } rm->candidate_list_end(&it); } return hit >= 0 && rm->select_candidate(z, hit); }
static string rcommit(RimeSessionId z) { RIME_STRUCT(RimeCommit, c); string o; if (rm->get_commit(z, &c)) { if (c.text) o = c.text; rm->free_commit(&c); } return o; }
static string rpre(RimeSessionId z, size_t *left)
{
	RIME_STRUCT(RimeContext, c); string o; if (!rm->get_context(z, &c)) return o;
	if (c.composition.preedit) { o = c.composition.preedit; if (left) { *left = 0; for (size_t i = c.composition.sel_start; i < o.size(); i++) if ((o[i] & 0xc0) != 0x80 && o[i] != ' ') ++*left; } }
	rm->free_context(&c); return o;
}
/* the letters s, the first of them taken as words */
static void feed(int k, const string &s, const Took &p, std::map<int, size_t> &np)
{
	RimeSessionId z = SS[k]; const char *g = rm->get_input(z); string cur = g ? g : "";
	if (cur == s && np[k] == p.size()) return;
	if (!cur.empty() && np[k] == p.size() && s.size() > cur.size() && !s.compare(0, cur.size(), cur)) { for (size_t i = cur.size(); i < s.size(); i++) rm->process_key(z, s[i], 0); g = rm->get_input(z); if (g && s == g) return; }
	rm->clear_composition(z); for (char c : s) rm->process_key(z, c, 0); for (auto &q : p) rtake(z, q.first); rcommit(z); np[k] = p.size();
}
int main(int n, char **v)
{
	if (n < 2) return 2;
	umask(077); string dir = v[1]; std::filesystem::create_directories(dir);
	PinyinIME ime(std::make_unique<PinyinDictionary>(), std::make_unique<UserLanguageModel>(DefaultLanguageModelResolver::instance().languageModelFileForLanguage("zh_CN")));
	for (auto [f, k] : { std::pair("sc.dict", PinyinDictionary::SystemDict), std::pair("extb.dict", PinyinDictionary::UserDict + 1) }) for (string d : { "/usr/share/libime/", "/usr/lib/aarch64-linux-gnu/libime/" }) if (std::filesystem::exists(d + f)) { while (ime.dict()->dictSize() <= (size_t)k) ime.dict()->addEmptyDict(); ime.dict()->load(k, (d + f).c_str(), PinyinDictFormat::Binary); break; }
	auto load = [&](const string &f, auto fn) { std::ifstream i(dir + f, std::ios::binary); if (i) try { fn(i); } catch (const std::exception &) { std::error_code e; std::filesystem::rename(dir + f, dir + f + ".bad", e); } };
	load("/user.dict", [&](std::istream &i) { ime.dict()->load(PinyinDictionary::UserDict, i, PinyinDictFormat::Binary); }); load("/user.history", [&](std::istream &i) { ime.model()->load(i); });
	{	/* two keyboards may run: the words that are learned belong to the first one */
		string u = dir + "/rime"; std::filesystem::create_directories(u); int lk = open((dir + "/rime.lock").c_str(), O_CREAT | O_RDWR | O_CLOEXEC, 0600); if (lk >= 0 && flock(lk, LOCK_EX | LOCK_NB)) { u += "-b"; std::filesystem::create_directories(u); }
		static string ud; ud = u; rm = rime_get_api(); RIME_STRUCT(RimeTraits, t); t.shared_data_dir = RD; t.user_data_dir = ud.c_str(); t.distribution_name = "flip5"; t.distribution_code_name = "flip5"; t.distribution_version = "1"; t.app_name = "rime.flip5"; t.min_log_level = 3; t.log_dir = "";
		rm->setup(&t); rm->initialize(&t); for (auto &z : SS) { z = rm->create_session(); if (!rm->select_schema(z, &z == SS + 3 ? "t9f" : "p26f")) return 3; for (auto o : { "emoji", "traditionalization", "ascii_mode", "full_shape" }) rm->set_option(z, o, False); }
	}
	Took took; std::map<int, size_t> np;
	int news = 0; auto save = [&]() {
		if (!news) return; news = 0;
		auto put = [&](const string &f, auto fn) { { std::ofstream o(dir + f + ".new", std::ios::binary); fn(o); if (!o.flush()) return; } std::error_code e; std::filesystem::rename(dir + f + ".new", dir + f, e); };
		try { put("/user.dict", [&](std::ostream &o) { ime.dict()->save(PinyinDictionary::UserDict, o, PinyinDictFormat::Binary); }); put("/user.history", [&](std::ostream &o) { ime.model()->save(o); }); } catch (const std::exception &) { }
	};
	ime.setNBest(1); ime.setFuzzyFlags({ PinyinFuzzyFlag::Inner, PinyinFuzzyFlag::InnerShort, PinyinFuzzyFlag::V_U, PinyinFuzzyFlag::VE_UE, PinyinFuzzyFlag::CommonTypo }); ime.setPartialLongWordLimit(4);
	for (auto &e : getPinyinMap()) if (e.flags() == PinyinFuzzyFlag::None) { string t(e.pinyin()); if (t.empty()) continue; SYL.insert(t); }
	for (auto &t : SYL) for (size_t k = 1; k <= t.size(); k++) PRE.insert(t.substr(0, k));
	PinyinPrediction pred; pred.setUserLanguageModel(ime.model()); pred.setPinyinDictionary(ime.dict()); std::vector<string> last; string l;
	string from9[4], D, hint; bool nine = false; std::vector<Read> H; std::vector<Tap> P; std::vector<std::vector<string>> old; std::vector<std::pair<string, size_t>> sel; std::vector<Pick> C; string lit;
	auto cost = [&](const string &t) { float c = 0; for (size_t i = 0; i < t.size() && i < P.size(); i++) { float k = 9; for (auto &p : P[i]) if (p.first == t[i]) k = std::min(k, p.second); c += k; } return c; };
	auto covers = [](const SentenceResult &c) { return c.sentence().empty() ? size_t(0) : c.sentence().back()->to()->index(); };
	auto rate = [&](Read &h) { auto &c = h.x->candidates(); float f = form(h.s); h.cost = cost(h.s); h.score = (c.empty() ? -60 : c[0].score()) - h.cost - (f < 0 ? 12 : 1.6f * f); };
	auto choose = [&](PinyinContext &x, const string &t, size_t to) { auto &c = x.candidates(); for (size_t i = 0; i < c.size(); i++) if (covers(c[i]) == to && c[i].toString() == t) { x.select(i); return true; } return false; };
	auto fresh = [&](const string &t) { Read h; h.x = std::make_unique<PinyinContext>(&ime); h.s = t; h.x->type(t); for (auto &c : sel) if (!choose(*h.x, c.first, c.second)) { h.x.reset(); break; } return h; };
	auto order = [&]() { std::stable_sort(H.begin(), H.end(), [&](const Read &a, const Read &b) { return a.score + (a.s == lit ? .6f : 0) > b.score + (b.s == lit ? .6f : 0); }); };
	auto wipe = [&]() { for (auto z : SS) { rm->clear_composition(z); rcommit(z); } took.clear(); np.clear(); D.clear(); nine = false; hint.clear(); H.clear(); P.clear(); old.clear(); sel.clear(); C.clear(); lit.clear(); };
	auto add = [&](const Tap &t) {
		size_t big = 0; for (auto &p : P) big = std::max(big, p.size()); bool keys9 = t.size() > 1 && t[0].second == t[1].second; static const size_t B9 = getenv("B9") ? atoi(getenv("B9")) : 14; size_t B = keys9 ? B9 : 7;
		std::vector<string> o; for (auto &h : H) o.push_back(h.s); old.push_back(o); P.push_back(t); lit += t[0].first;
		if (H.empty()) { H.emplace_back(); H[0].x = std::make_unique<PinyinContext>(&ime); }
		struct Kid { size_t par; char c; float score; }; std::vector<Kid> K; float top = -1e9;
		std::vector<std::vector<Kid>> part(H.size());
		for (size_t i = 0; i < H.size(); i++) for (auto &p : t) {
			string n = H[i].s + p.first; bool is = n == lit; float f = form(n); if (!is && f < 0) continue; if (keys9 && f >= 1 && P.size() > 3) continue;	/* first letters only: just for short words */
			auto &x = *H[i].x; if (!x.type(string(1, p.first))) continue;
			auto &c = x.candidates(); float sc = (c.empty() ? -60 : c[0].score()) - cost(n) - (f < 0 ? 12 : 1.6f * f); x.backspace(); part[i].push_back({ i, p.first, sc });
		}
		for (auto &q : part) for (auto &k : q) { K.push_back(k); top = std::max(top, k.score); }
		std::stable_sort(K.begin(), K.end(), [](const Kid &a, const Kid &b) { return a.score > b.score; });
		std::vector<Read> N; std::set<size_t> used; size_t kept = 0;
		std::vector<int> from;
		for (auto &k : K) { string n = H[k.par].s + k.c; bool is = !keys9 && n == lit; if (!is && (kept >= B || k.score < top - (keys9 ? 6.5f : 8))) continue; kept++; N.emplace_back(); N.back().s = n; N.back().score = k.score; from.push_back(used.insert(k.par).second ? (int)k.par : -1); }
		for (size_t i = 0; i < N.size(); i++) if (from[i] >= 0) { N[i].x = std::move(H[from[i]].x); N[i].x->type(string(1, N[i].s.back())); } else N[i].x = std::move(fresh(N[i].s).x);
		N.erase(std::remove_if(N.begin(), N.end(), [](const Read &h) { return !h.x; }), N.end());
		for (auto &h : N) h.cost = cost(h.s);
		H = std::move(N); if (H.empty()) { Read h = fresh(lit); if (!h.x) { sel.clear(); h = fresh(lit); } rate(h); H.push_back(std::move(h)); } order();
	};
	auto back = [&]() {
		if (P.empty()) return; if (!took.empty()) { took.pop_back(); return; } if (nine) { D.pop_back(); P.pop_back(); if (P.empty()) wipe(); return; }
		P.pop_back(); lit.pop_back(); if (P.empty()) { wipe(); return; }
		std::vector<Read> N; std::set<string> seen; for (auto &h : H) { h.s.pop_back(); if (!seen.insert(h.s).second) continue; h.x->backspace(); rate(h); N.push_back(std::move(h)); }
		for (auto &t : old.back()) if (t.size() == P.size() && (took.empty() || t.substr(0, took.back().second) == lit.substr(0, took.back().second)) && seen.insert(t).second) { Read h = fresh(t); rate(h); N.push_back(std::move(h)); }
		old.pop_back(); H = std::move(N); order();
	};
	/* the words of the best reading; for nine keys also those of the next readings */
	auto collect = [&]() {
		C.clear();
		if (nine) {	/* Rime reads the nine keys itself */
			from9[3] = D; feed(3, D, took, np); hint.clear(); RimeCandidateListIterator it{}; int k = 0; if (rm->candidate_list_begin(SS[3], &it)) { while (k < 100 && rm->candidate_list_next(&it)) { if (!k) hint = it.candidate.comment ? it.candidate.comment : ""; C.push_back({ it.candidate.text, 3, k++ }); } rm->candidate_list_end(&it); } return;
		}
		if (H.empty()) return; std::set<string> seen; bool keys9 = false; for (auto &p : P) if (p.size() > 1 && p[0].second == p[1].second) keys9 = true;
		std::vector<std::vector<string>> L(3); size_t top = took.empty() ? 0 : took.back().second; int nr = 1; from9[0] = H[0].s;
		auto list = [&](int k, int most) { RimeCandidateListIterator it{}; if (rm->candidate_list_begin(SS[k], &it)) { while ((int)L[k].size() < most && rm->candidate_list_next(&it)) L[k].push_back(it.candidate.text); rm->candidate_list_end(&it); } };
		feed(0, H[0].s, took, np); list(0, 90);
		for (size_t r = 1; r < H.size() && nr < (keys9 ? 3 : 2); r++) if (H[r].score > H[0].score - (keys9 ? 2.5 : 3) && H[r].s.substr(0, top) == H[0].s.substr(0, top)) { from9[nr] = H[r].s; feed(nr, H[r].s, took, np); list(nr, keys9 ? 24 : 8); nr++; }
		auto put = [&](int r, size_t i) { if (i < L[r].size() && C.size() < 120 && seen.insert(L[r][i]).second) C.push_back({ L[r][i], r, (int)i }); };
		for (int r = 0; r < nr; r++) put(r, 0); for (size_t i = 1; i < 8; i++) put(0, i);
		for (size_t i = 1; i < 24; i++) for (int r = 1; r < nr; r++) put(r, i);
		for (size_t i = 8; i < L[0].size(); i++) put(0, i);
	};
	auto parse = [](const string &a) { Tap t; size_t i = 0; while (i < a.size()) { char c = a[i++]; float k = 0; if (i < a.size() && a[i] == ':') { size_t e = a.find(',', i); k = strtof(a.substr(i + 1, e == string::npos ? e : e - i - 1).c_str(), 0); i = e == string::npos ? a.size() : e; } if (i < a.size() && a[i] == ',') i++; if (islower(c) || c == '\'') t.push_back({ c, k }); } return t; };
	while (std::getline(std::cin, l)) {
		string out, a = l.size() > 2 ? l.substr(2) : ""; std::vector<string> next; char o = l.empty() ? 0 : l[0];
		try {
			auto taken = [&](const string &rd) { Read h; h.x = std::make_unique<PinyinContext>(&ime); h.x->type(rd); last = { out }; if (choose(*h.x, out, rd.size()) && h.x->selected()) { last = h.x->selectedWords(); h.x->learn(); } wipe(); if (++news >= 15) save(); };
			if (o == 'k' || o == 'R') { if (o == 'R') back(); Tap t = parse(a); if (!t.empty() && P.empty()) nine = t.size() > 1 && t[0].second == t[1].second;
				if (nine && !t.empty() && P.size() < 60) { P.push_back(t); D += t[0].first == '\'' ? '\'' : "22233344455566677778889999"[t[0].first - 'a']; } else if (!t.empty() && P.size() < 60) add(t); }
			else if (o == 'b') back();
			else if (o == 's') { size_t i = strtoul(a.c_str(), 0, 10);
				if (i < C.size()) { Pick p = C[i]; string rd = from9[p.r]; rm->select_candidate(SS[p.r], p.i); out = rcommit(SS[p.r]); size_t left = 0;
					if (out.empty()) { rpre(SS[p.r], &left); if (!left) { rm->commit_composition(SS[p.r]); out = rcommit(SS[p.r]); } }
					if (!out.empty()) taken(nine ? [&] { string t; for (char c : hint) if (c != ' ') t += c; return t; }() : rd); else { size_t to = rd.size() - std::min(left, rd.size()); string head = rd.substr(0, to); if (nine) { took.push_back({ p.t, to }); np[3] = took.size(); } else { if (p.r) { std::swap(SS[0], SS[p.r]); std::swap(np[0], np[p.r]); }
						took.push_back({ p.t, to }); np[0] = took.size(); H.erase(std::remove_if(H.begin(), H.end(), [&](const Read &h) { return h.s.substr(0, to) != head; }), H.end()); lit = rd; order(); std::stable_partition(H.begin(), H.end(), [&](const Read &h) { return h.s == rd; }); } } }
				else if (C.empty() && !P.empty()) { out = lit; wipe(); } }
			else if (o == 'r') { if (nine) { for (auto &w : took) out += w.first; for (char c : hint) if (c != ' ') out += c; } else out = lit; wipe(); }
			else if (o == 'x') { wipe(); last.clear(); }
			else if (o == 'l') { last.push_back(a); if (last.size() > 4) last.erase(last.begin()); ime.model()->history().add(last); news++; }
			else if (o == 'n') { string s; for (auto &w : last) s += w; if (last.empty() || a.size() < s.size() || a.compare(a.size() - s.size(), string::npos, s)) { size_t i = a.size(); while (i && (a[--i] & 0xc0) == 0x80); last = { a.substr(i) }; } next = pred.predict(last, 14); }
		} catch (const std::exception &) { wipe(); }
		collect(); std::vector<string> c; for (auto &p : C) c.push_back(p.t);
		std::cout << "{\"out\":" << q(out) << ",\"pre\":" << q(nine ? [&] { string t; for (auto &w : took) t += w.first; return t + hint; }() : H.empty() ? "" : rpre(SS[0], nullptr)) << ",\"c\":" << list(c) << ",\"next\":" << list(next) << "}" << std::endl;
	}
	save(); for (auto z : SS) rm->destroy_session(z); rm->finalize(); return 0;
}
