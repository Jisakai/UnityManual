"""Index the selected English Unity documentation archive without a browser."""
from contextlib import closing
import io
import json
import posixpath as posix
import re
import sqlite3
import sys
import zipfile
import zlib
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import unquote
from lxml import html
from PIL import Image
import resvg_py

ROOT = 'Documentation/en/'
HEADS = {'h1','h2','h3','h4','h5','h6'}
SPACING = re.compile(r'\s+')

def compact(s):
    return SPACING.sub(' ',s or '').strip()

def normalize(base, ref):
    if not ref:
        return ''
    dest, _, anchor = unquote(ref).partition('#')
    dest=dest.split('?')[0].replace('\\','/')
    dest=re.sub(r'^https?://docs\.unity3d\.com/(Manual/|ScriptReference/)',r'/\1',dest)
    if ':' in dest or dest.startswith('//'):
        return ref if ref.startswith(('http://','https://')) else ''
    dest=posix.normpath(posix.join(posix.dirname(base),dest)).lstrip('/') if dest else base
    dest=dest.removesuffix('.html')
    if dest=='Manual/index': dest='Manual/UnityManual'
    return dest+('#'+anchor if anchor else '')

def plain(spans):
    return ''.join(r[0] for r in spans)

def spans(el, base, list_item=False):
    out=[]
    def add(s, style, to):
        s=SPACING.sub(' ', s or '')
        if not out or out[-1][0].endswith((' ','\n')): s=s.lstrip()
        if not s:return
        if out and out[-1][1:]==[style,to]:out[-1][0]+=s
        else:out.append([s,style,to])
    def newline():
        if out and not out[-1][0].endswith('\n'): out[-1][0]+='\n'
    def walk(e,style=0,to=''):
        if not isinstance(e.tag,str) or e.get('aria-hidden')=='true' or e.get('class') in ('tooltiptext','search-words') or e.tag in ('style','script'):return
        if list_item and e.tag in ('ul','ol','pre','figure','table'):return
        if e.tag in ('br','p','li'):newline()
        if e.tag=='li':add('• ',style,to)
        if e.tag=='br':return
        if e.tag in ('strong','b','th'):style|=1
        if e.tag in ('em','i'):style|=2
        if e.tag in ('code','kbd','tt'):style|=4
        if e.tag=='a' and e.get('href'):to=normalize(base,e.get('href'))
        if e.get('class')=='tooltip':
            links=e.xpath('.//a[@href]/@href')
            if links and not to:to=normalize(base,links[0])
        add(e.text,style,to)
        for c in e:
            walk(c,style,to);add(c.tail,style,to)
    if list_item:
        add(el.text,0,'')
        for c in el:walk(c);add(c.tail,0,'')
    else:walk(el)
    while out:
        out[-1][0]=out[-1][0].rstrip()
        if out[-1][0]:break
        out.pop()
    return out

def parse(source, path):
    manual=path.startswith('Manual/')
    # Parse only the article: no page chrome, scripts, feedback or tracking.
    if manual:
        part=source.partition('id="_leavefeedback"></div>')[2].partition('<div id="_content">')[0]
        if not part:raise ValueError(path)
        root=html.fragment_fromstring(part,create_parent='article')
        title=next(n for n in root if n.tag in HEADS)
        children=list(title.itersiblings())
    else:
        start=source.find('<h1')
        if start<0:return '',[]
        end=source.find('</h1>',start)+5
        title=html.fragment_fromstring(source[start:end])
        part=source[end:].partition('<div class="footer')[0]
        pos=part.find('<div class="subsection')
        if pos>=0:part=part[pos:]
        elif path!='ScriptReference/index':return compact(title.text_content()),[]
        root=html.fragment_fromstring(part,create_parent='article')
        children=list(root)
    result=[];pending=[]
    def emit(kind,**fields):
        b=dict(kind=kind,**fields)
        if pending:b['anchors']=pending.copy();pending.clear()
        result.append(b)
    def picture(e,caption=''):
        src=normalize(path,e.get('src'))
        if src:emit('image',src=src,text=compact(caption or e.get('alt')))
    def visit(e,depth=0):
        t=e.tag;cls=e.get('class','');
        if not isinstance(t,str) or t in ('script','style','button','noscript','nav') or cls in ('clear','search-words','nextprev clear','suggest','scrollToFeedback','feedback','footer-wrapper'):return
        if e.get('id'):pending.append(e.get('id'))
        if e.get('name'):pending.append(e.get('name'))
        if t in HEADS or t in ('li','p','td','a','table'):
            pending.extend(e.xpath('.//a[@name]/@name'))
        if t in HEADS:
            runs=spans(e,path)
            if runs:emit('heading',level=int(t[1]),runs=runs,text=plain(runs))
        elif t=='pre':
            for br in e.iter('br'):br.tail='\n'+(br.tail or '')
            lang=(e[0].get('class','') if len(e) and e[0].tag=='code' else cls).removeprefix('lang-')
            lang='C#' if lang.lower() in ('csharp','cs','c#','codeexamplecs') else lang
            text=e.text_content().strip('\r\n').rstrip().replace('\r\n','\n').replace('\t','    ')
            if text:emit('code',text=text,lang=lang)
        elif t=='table':
            rows=[]
            for tr in e.xpath('./tr|./thead/tr|./tbody/tr|./tfoot/tr'):
                row=[spans(td,path) for td in tr if td.tag in ('td','th')]
                if row:rows.append(row)
            if rows:emit('table',rows=rows,header=bool(e.find('.//th') is not None))
            for im in e.iter('img'):picture(im)
        elif t in ('ul','ol'):
            num=int(e.get('start','1')) if e.get('start','1').isdigit() else 1
            for child in e:
                if child.tag!='li':visit(child,depth);continue
                runs=spans(child,path,True)
                if runs:emit('item',text=f'{num}.' if t=='ol' else '•',level=depth,runs=runs)
                num+=1
                for sub in child:
                    if sub.tag in ('ul','ol','figure','pre','table','img'):visit(sub,depth+1)
                    elif isinstance(sub.tag,str):
                        for img in sub.iter('img'):picture(img)
        elif t=='figure':
            caption=e.find('figcaption')
            for im in e.iter('img'):picture(im,caption.text_content() if caption is not None else '')
        elif t=='img':picture(e)
        elif cls=='id2-frontpage-card' and e.find('.//img') is not None and e.find('h3') is not None:
            head=e.find('h3');pic=e.find('.//img');dest=head.find('.//a');para=e.find('p')
            emit('feature',text=compact(head.text_content()),src=normalize(path,pic.get('src')),target=normalize(path,dest.get('href')) if dest is not None else '',runs=spans(para,path) if para is not None else [])
        elif cls.startswith('signature-CS'):
            line=compact(e.text_content().replace('Declaration','',1))
            if line:emit('code',lang='C#',text=line)
        elif t in ('section','div','article','dl','aside','main') and len(e):
            if compact(e.text):emit('p',runs=[[compact(e.text),0,'']])
            for c in e:
                visit(c,depth)
                if compact(c.tail):emit('p',runs=[[compact(c.tail),0,'']])
        elif t!='hr':
            runs=spans(e,path)
            if runs:
                label=plain(runs).lower().lstrip()
                kind='note' if t=='blockquote' or label.startswith(('note:', 'tip:', 'important:', 'warning:', 'caution:')) else 'p'
                emit(kind,runs=runs)
            for im in e.iter('img'):picture(im)
    for c in children:visit(c)
    return compact(title.text_content()),result

def words(blocks):
    for b in blocks:
        if b.get('text'):yield b['text']
        if b.get('runs'):yield plain(b['runs'])
        for row in b.get('rows',[]):
            for cell in row:yield plain(cell)

def image_source(z, originals, name):
    original = originals.get(name.lower())
    content = z.read(ROOT + original) if original else b''
    # Unity 6.5 references a PNG for this figure but ships a JPEG.
    if not content and name == 'uploads/Main/profiler-module-editor-user-counters.png':
        alternate = originals.get('uploads/main/profiler-module-editor-user-counters.jpg')
        if alternate:
            content = z.read(ROOT + alternate)
    return content

def edition(z):
    toc = json.loads(z.read(ROOT + 'Manual/docdata/toc.json'))
    title = next((n['title'] for n in toc['children'] if n.get('link') == 'UnityManual'), '')
    match = re.search(r'(?<![0-9.])(6[.][0-9]|2022[.]3)(?![0-9.])', title)
    if not match:
        raise ValueError('This is not a supported English Unity documentation ZIP.')
    return match[1]


def index(z, out, version='6.5'):
    detected = edition(z)
    if detected != version:
        raise ValueError(f'This ZIP is for Unity {detected}. Select Unity {detected} instead of {version}.')
    named = re.fullmatch(r'Manual-([0-9]+[.][0-9]+)[.]db', out.name, re.IGNORECASE)
    if named and named[1] != detected:
        raise ValueError(f'This ZIP is for Unity {detected}. Use Manual-{detected}.db.')
    if out.exists():
        raise FileExistsError(f'{out.name} already exists.')
    toc=json.loads(z.read(ROOT+'Manual/docdata/toc.json'))
    out.parent.mkdir(parents=True,exist_ok=True)
    with TemporaryDirectory(dir=out.parent) as folder:
        tmp = Path(folder) / 'index.building'
        with closing(sqlite3.connect(tmp)) as db:
            populate(db, z, toc, version)
        # Publish without replacing a library created during indexing.
        if sys.platform == 'win32':
            tmp.rename(out)
        else:
            out.hardlink_to(tmp)
    print('Index built:', out.stat().st_size, 'bytes', flush=True)


def populate(db, z, toc, version):
    db.executescript('''
    PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; PRAGMA temp_store=MEMORY;

    CREATE TABLE pages(id INTEGER PRIMARY KEY,path TEXT UNIQUE NOT NULL,title TEXT NOT NULL,body BLOB NOT NULL);
    CREATE TABLE toc(path TEXT NOT NULL,title TEXT NOT NULL,depth INTEGER NOT NULL);
    CREATE TABLE media(path TEXT PRIMARY KEY COLLATE NOCASE,w INTEGER,h INTEGER,data BLOB);
    CREATE VIRTUAL TABLE search USING fts5(title,body,content='',tokenize='unicode61 remove_diacritics 2');
    ''')
    db.execute('PRAGMA user_version=' + str(int(version.replace('.', ''))))
    # These 2022.3 chapter dividers have a literal "null" TOC link and only
    # an h1 in the archive. Turn them into indexes of their own child pages.
    dividers = {'Audio Reference':'AudioReference', 'Event System Reference':'EventSystemReference',
                'Provider setup':'xrsdk-provider-setup-landing', 'Interfaces':'xrsdk-interfaces-landing'}
    sections = {}
    def add(nodes,d):
        for n in nodes or ():
            name, link = n['title'].strip(), n['link']
            if version == '2022.3' and link == 'null' and name in dividers:
                link = dividers[name]
                sections['Manual/'+link] = n['children']
            db.execute('insert into toc values (?,?,?)',('Manual/'+link,name,d))
            add(n.get('children'),d+1)
    add(toc['children'],0)
    files=[x[len(ROOT):] for x in z.namelist() if x.startswith(ROOT)]
    pages=[x[:-5] for x in files if x.endswith('.html') and x.startswith(('Manual/','ScriptReference/')) and not x.endswith('/30_search.html') and x!='Manual/index.html']
    images=set();missing=[];count=0
    version_url = 'docs.unity3d.com/' + ('6000.' + version[2:] if version.startswith('6.') else version) + '/Documentation/'
    for i,p in enumerate(pages):
        if i % 500 == 0:
            print(f'Pages {i} {len(pages)}', flush=True)
        content=z.read(ROOT+p+'.html').decode('utf-8-sig').replace(version_url, 'docs.unity3d.com/')
        title,blocks=parse(content,p)
        if not blocks and p in sections:
            blocks = [dict(kind='item', text='•', runs=[[child['title'].strip(), 0, 'Manual/'+child['link']]])
                      for child in sections[p]]
        if not title or not blocks:
            if p.startswith('Manual/'):raise ValueError('Empty article: '+p)
            missing.append(p);continue
        images.update(b['src'] for b in blocks if 'src' in b)
        body=zlib.compress(json.dumps(blocks,separators=(',',':'),ensure_ascii=False).encode(),3)
        ident=db.execute('insert into pages(path,title,body) values(?,?,?)',(p,title,body)).lastrowid
        db.execute('insert into search(rowid,title,body) values(?,?,?)',(ident,title,' '.join(words(blocks))))
        count+=1
    print('Building search index...', flush=True)
    print('Indexed',count,'pages;',len(missing),'non-articles skipped',missing[:4],flush=True)
    db.execute("insert into search(search) values('optimize')")
    db.commit()
    originals={x.lower():x for x in files}
    absent=[]
    for seq, name in enumerate(sorted(images)):
        if seq % 100 == 0: print(f'Images {seq} {len(images)}', flush=True)
        content=image_source(z,originals,name)
        if not content:
            absent.append(name);continue
        if name.lower().endswith('.svg'):
            svg=content.decode('utf-8-sig')
            # resvg-py cannot size Inkscape's physical mm units. Use its coordinate system.
            box=re.search(r'<svg\b[^>]*\bviewBox="([^"]+)"',svg)
            if box:
                _,_,vw,vh=re.split(r'[ ,]+',box[1].strip())
                svg=re.sub(r'\b(width|height)="[0-9.]+mm"',lambda m:f'{m[1]}="{vw if m[1]=="width" else vh}"',svg,count=2)
            content=resvg_py.svg_to_bytes(svg_string=svg,width=1800)
        with Image.open(io.BytesIO(content)) as im:w,h=im.size
        db.execute('insert or ignore into media values(?,?,?,?)',(name,w,h,content))
    print('Missing image references:',len(absent),absent[:10]);print('Media',db.execute('select count(*) from media').fetchone()[0]);print(db.execute("select substr(path,1,instr(path,'/')-1),count(*) from pages group by 1").fetchall())
    db.commit()
    assert db.execute('pragma quick_check').fetchone()==('ok',)


if __name__=='__main__':
    with zipfile.ZipFile(sys.argv[1]) as z:index(z,Path(sys.argv[2]),edition(z))
