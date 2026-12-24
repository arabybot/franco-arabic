# Makes ../words.txt from colloquial.py and ar_50k.txt (github.com/hermitdave/FrequencyWords, content/2018/ar).
# Usage: cd build; python3 make_words.py 32000
import re,math,json,sys
sys.path.insert(0,'.')
import colloquial as lex
D={}
def add(w,s):
    w=w.strip()
    if w and re.fullmatch('[\u0621-\u064a]+',w): D[w]=max(D.get(w,0),s)
for n,(t,s) in enumerate([(lex.T1,6.6),(lex.T2,5.6),(lex.T3,4.7),(lex.IRR,5.3),(lex.NAMES,4.9),(lex.GULF,4.5),(lex.LEV,4.5),(lex.LOAN,4.4)]):
    for w in t.split(): add(w,s)
for e in lex.V.split('|'):
    a,b,c,t=e.split(); s={'1':5.2,'2':4.6,'3':4.0}[t]
    end=a[:-1] if a[-1] in 'ىا' and len(a)>2 else a
    add(a,s); add(end+'ت',s-.2); add((a[:-1] if a[-1] in 'ىايي' and len(a)>2 and a not in('نسي','صحي','مشي') else a)+'وا',s-.2)
    for x,d in (('ت',0),('تي',-.4),('نا',-.2),('توا',-.6)): add(b+x,s+d)
    cc=c if c[-1]!='ى' else c[:-1]
    for p,d in (('أ',0),('ت',0),('ي',0),('ن',-.2),('ب',.1),('بت',.1),('بي',.1),('بن',-.2),('ه',.1),('هت',0),('هي',0),('هن',-.1),('',-.3)):
        if p=='أ' and c[0]=='ا': add('آ'+c[1:],s); continue
        add(p+c,s+d)
        if p[-1:] in('ت','ي'): add(p+(cc[:-1] if cc[-1] in'ي' else cc)+'وا',s+d-.4)
        if p[-1:]=='ت' and c[-1] not in'يى': add(p+c+'ي',s+d-.4)
pub={}
for l in open('ar_50k.txt',encoding='utf-8'):
    w,_,n=l.rstrip('\n').rpartition(' ')
    w=re.sub('[\u064b-\u0652\u0640]','',w)
    if re.fullmatch('[\u0621-\u064a]{1,14}',w): pub[w]=pub.get(w,0)+int(n)
RUDE=set('''خرا خراء خرة طيز طيزك طيزي طيزه كس كسك كسي كسمك زب زبي زبك زبر قضيب قضيبي قضيبك قضيبه قحبة قحاب شرموطة شرموط شراميط عاهرة عاهرات عاهر العاهرة العاهرات العاهر عاهرتك عاهرتي داعرة الداعرة نيك ينيك نيكني انيك أنيك نياكة متناك متناكة منيوك منيك خول خولات لبوة معرص معرصين عرص لوطي لواط شاذ شواذ الشواذ الشاذ مضاجعة ضاجع ضاجعت ضاجعتها ضاجعها يضاجع تضاجع مضاجعتها أضاجع أضاجعها أضاجعك تضاجعني يضاجعها تضاجعها تضاجعين اللعينة اللعين اللعنة لعينة لعين لعنة تبا تبًا سحقا هراء الهراء مؤخرتك مؤخرتي مؤخرته مؤخرتها مؤخرة المؤخرة مؤخراتكم حقير حقيرة الحقير الحقيرة سافل سافلة السافل السافلة ساقطة وغد الوغد أوغاد الأوغاد حلمات ثدي ثديي ثديها أثداء ثديين نهود نهديك جنس مهبل المهبل مهبلي مهبلك مهبلها إباحي إباحية اباحية الإباحية احتلام استمناء يستمني تستمني أستمني خصيتي خصيتاي خصيتيك خصية خصيتين خصيتيه احا أحا'''.split())  # film subtitles are full of them
hand=len(D); N=int(sys.argv[1]) if len(sys.argv)>1 else 32000
for w,n in sorted(pub.items(),key=lambda x:-x[1])[:N]:
    # formal words count a little less than the words people really type in Franco
    if len(w)==1 and w not in 'وب' or w in RUDE: continue
    add(w,round(math.log10(n)-.55,2))
W=sorted(D); print(hand,len(W),file=sys.stderr)
# one line per word: word + one weight letter (a = weakest)
out='\n'.join(w+chr(97+max(0,min(25,round((D[w]-1.2)/.22)))) for w in W)
open('../words.txt','w',encoding='utf-8').write(out)
import gzip; print('bytes',len(out.encode()),'gz',len(gzip.compress(out.encode(),9)),file=sys.stderr)
