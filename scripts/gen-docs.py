import os, re, glob, shutil, textwrap
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); os.chdir(R)
C='crates/shadcn-rune/src/components'; G='examples/gallery/src'
OUT='docs/components'; IMG='docs/screenshots/scenes'
os.makedirs(OUT,exist_ok=True); os.makedirs(IMG,exist_ok=True)
SKIP={'mod','part','overlay'}
gallery={f:open(f'{G}/{f}').read() for f in os.listdir(G) if f.endswith('.rs')}
# gallery fn name -> scene (light, rune only)
fn_scene={'dialog_section':'dialogs','alert_section':'alert','sheet_section':'sheet-right','hover_section':'hovercard','drawer_section':'drawer-right',
 'dropdown_section':'dropdown','context_section':'context','menubar_section':'menubar','nav_section':'navmenu','command_section':'command',
 'combobox_section':'combobox','calendar_section':'calendar','native_select_section':'nativeselect','scroll_area_section':'scrollarea',
 'resizable_section':'resizable','carousel_section':'carousel','sonner_section':'sonner','chart_section':'chart','sidebar_page':'sidebar'}
file_scene={'buttons.rs':'buttons','forms.rs':'forms','inputs.rs':'inputs','display.rs':'display','controls.rs':'controls','layout.rs':'layout','blocks.rs':'blocks','popups.rs':'popups'}
def camel(n): return ''.join(p.capitalize() for p in n.split('_'))
def title(n): return ' '.join('OTP' if p=='otp' else p.capitalize() for p in n.split('_'))
# mod.rs re-exports per module
reexp={}
for l in open(f'{C}/mod.rs'):
    m=re.match(r'pub use ([a-z_]+)::(\w+)(?: as (\w+))?;',l)
    if m: reexp.setdefault(m[1],[]).append(m[3] or m[2])
def balanced_expr(src,i):
    d=0;j=i
    while j<len(src):
        ch=src[j]
        if ch in '([{': d+=1
        elif ch in ')]}':
            d-=1
            if d<0: break
        elif ch in ';,' and d==0: break
        elif ch=='"':
            j+=1
            while src[j]!='"': j+= 2 if src[j]=='\\' else 1
        j+=1
    return src[i:j]
def reindent(code):
    lines=code.split('\n')
    if len(lines)<2: return code
    rest=[l for l in lines[1:] if l.strip()]
    ind=min(len(l)-len(l.lstrip()) for l in rest) if rest else 0
    base=ind-4 if ind>=4 else 0
    return '\n'.join([lines[0]]+[l[base:] if l.strip() else l for l in lines[1:]])
def find_usage(types):
    best=None
    for t in types:
        for f,src in gallery.items():
            for m in re.finditer(r'\b'+re.escape(t)+r'::(new|build|from|default)\b|\b'+re.escape(t)+r'\b\s*\{',src):
                if src[:m.start()].rstrip().endswith(('use','::')) : continue
                line_start=src.rfind('\n',0,m.start())
                if src[line_start:m.start()].strip().startswith(('use ','//')): continue
                expr=balanced_expr(src,m.start()).strip()
                nl=expr.count('\n')
                if nl>26: continue
                fns=re.findall(r'^(?:pub )?fn (\w+)',src[:m.start()],re.M)
                cand=(expr, f, (fns[-1] if fns else ''), nl)
                if 'build(' in expr or 'Menu' in t: return cand
                best=best or cand
    return best
def parse(path):
    raw=open(path).read()
    def flat(m):
        docs='\n'.join(l.strip() for l in (m.group(1) or '').split('\n') if l.strip().startswith('///'))
        return (docs+'\n' if docs else '')+f'part!({m.group(2)} {m.group(3)}, {m.group(4)});'
    raw=re.sub(r'part!\(((?:\s*///[^\n]*\n)*)\s*(box|text|line)\s+(\w+),\s*((?:"(?:[^"\\]|\\.)*")|[A-Za-z_:]+)\s*\);',flat,raw)
    src=raw.split('\n')
    moddoc=[];i=0
    while i<len(src) and src[i].startswith('//!'): moddoc.append(src[i][3:].lstrip(' ') if len(src[i])>3 else ''); i+=1
    items=[];docs=[];cur=None;enum=None
    while i<len(src):
        l=src[i]
        if l.startswith('///'): docs.append(l[3:].lstrip(' ')); i+=1; continue
        if l.strip().startswith('#['): i+=1; continue
        m=re.match(r'part!\((box|text|line) (\w+), (.*)\);\s*$',l)
        if m:
            kind,name,cls=m.groups(); cls=cls.strip().strip('"') if cls.strip().startswith('"') else '(see source)'
            new=f'new() -> Self' if kind=='box' else 'new(label: impl Into<String>) -> Self'
            meths=[{'name':'new','sig':new,'doc':['Creates the container.' if kind=='box' else 'Creates the text with this label.']},
                   {'name':'class','sig':'class(class: impl AsRef<str>) -> Self','doc':[]},
                   {'name':'child','sig':'child(child: El) -> Self','doc':[]},
                   {'name':'children','sig':'children(children: impl IntoIterator<Item = El>) -> Self','doc':[]},
                   {'name':'style','sig':'style(&self, theme: &Theme) -> Style','doc':['The base classes parsed into a `Style`.']},
                   {'name':'build','sig':'build(theme: &Theme) -> El','doc':[]}]
            items.append({'kind':'struct','name':name,'doc':[f'Base classes: `{cls}`.'] if cls else docs,'methods':meths,'variants':[]}); docs=[]; i+=1; continue
        m=re.match(r'pub (struct|enum|type) (\w+)',l)
        if m:
            it={'kind':m[1],'name':m[2],'doc':docs,'methods':[],'variants':[]}; items.append(it)
            if m[1]=='enum' and l.rstrip().endswith('{'):
                j=i+1
                while not src[j].startswith('}'):
                    v=re.match(r'    (\w+)\s*[,({]',src[j])
                    if v: it['variants'].append(v[1])
                    j+=1
            docs=[]; i+=1; continue
        m=re.match(r'impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)? \{',l)
        if m: cur=m[1]; docs=[]; i+=1; continue
        if l.startswith('}'): cur=None; docs=[]; i+=1; continue
        m=re.match(r'(\s*)pub (?:const )?fn (\w+)',l)
        if m and (m[1]=='' or (cur and m[1]=='    ')):
            sig=l
            while not re.search(r'\{\s*$|;\s*$|\}\s*$|\bwhere\b',sig) : i+=1; sig+=' '+src[i].strip()
            sig=sig.split(' {')[0].rstrip('{ ;').strip()
            f={'name':m[2],'sig':sig,'doc':docs}
            if m[1]=='': items.append({'kind':'fn','name':m[2],'doc':docs,'sig':sig,'methods':[],'variants':[]})
            else:
                tgt=next((x for x in items if x['name']==cur),None)
                if tgt: tgt['methods'].append(f)
            docs=[]; i+=1; continue
        if l.strip()=='' or not l.startswith('//'): docs=[] if not l.startswith(' ') else docs
        i+=1
    return moddoc,items
def short(sig):
    s=re.sub(r'^\s*pub (const )?fn ','',sig)
    s=re.sub(r'\bmut self\b|\bself\b','self',s)
    s=re.sub(r'\(\s*self,\s*','(',s); s=s.replace('(self)','()'); s=re.sub(r',\s*\)',')',s)
    s=re.sub(r'\s+',' ',s)
    return s
def first(doc): 
    t=' '.join(doc).strip(); m=re.match(r'(.+?[.!?])(\s|$)',t); return (m[1] if m else t)

GENERIC={
 'build':"Builds the Rune element for `theme`. Add it to the tree with `.child(..)`.",
 'class':"Extra Tailwind classes, merged after the component's own (like React's `className`).",
 'classes':"The merged class string the component applies: base, variant, size, then your `class`.",
 'resolved_style':"The class string parsed into a `Style` against `theme`.",
 'child':"Adds one child element.",
 'children':"Adds several child elements.",
 'disabled':"Disables it: 50% opacity and no pointer events.",
 'name':"The name as written in shadcn (for example `\"outline\"`).",
 'size':"The `size` prop.",
 'variant':"The `variant` prop.",
 'open':"Whether it is open. The caller owns this state.",
 'value':"The current value. The caller owns this state.",
 'icon':"Adds an icon.",
 'label':"The text label.",
 'invalid':"Marks it `aria-invalid`: destructive border and ring.",
 'side':"Which side of the trigger or window it appears on.",
 'align':"Alignment against the trigger (`start`, `center`, `end`).",
 'side_offset':"Gap between the trigger and the popup, in points.",
 'orientation':"`horizontal` or `vertical`.",
 'placeholder':"Placeholder text shown while empty.",
 'active':"Which item is active. The caller owns this state.",
 'trigger':"The element that opens it.",
 'item':"Adds one item.",
 'items':"Adds several items.",
 'content':"The content element.",
 'content_class':"Extra classes for the content.",
 'trigger_class':"Extra classes for the trigger.",
 'description':"The description text.",
 'shortcut':"Shortcut hint shown at the end of the row.",
 'separator':"Adds a separator.",
 'checked':"Whether it is checked. The caller owns this state.",
 'selected':"Which entry is selected.",
 'query':"The current search query.",
 'inset':"Adds left padding so it lines up with items that have an icon.",
 'collapsed':"Whether the sidebar is collapsed to icons.",
 'icon_only':"Shows only the icon.",
 'aria_label':"The accessible name.",
 'color':"Overrides the color.",
 'legend':"Shows the legend.",
 'length':"How many slots or characters.",
 'vertical':"Lays it out vertically.",
 'style':"Applies a `Style` directly.",
 'show_close_button':"Shows or hides the close (x) button.",
 'on_press':"Handler run when pressed. Receives the app state.",
 'on_press_tx':"Like `on_press`, with a `Tx` for scheduling work.",
 'on_change':"Called when the value changes. Receives the app state and the new value.",
 'on_toggle':"Called when toggled, with the app state and the new state.",
 'on_toggle_tx':"Like `on_toggle`, with a `Tx` for scheduling work.",
 'on_open_change':"Called when it opens or closes (trigger press, Escape, outside press).",
 'on_close':"Called when it is dismissed.",
 'on_select':"Called when an entry is picked.",
 'on_submit':"Called on Enter.",
 'on_search':"Called when the search text changes.",
 'on_edit':"Called as the text is edited.",
 'on_active':"Called when the active item changes (hover or arrow keys).",
}
def describe(m,typ):
    if m['doc']: return first(m['doc'])
    n=m['name']; sig=m['sig']
    if n=='new':
        return "Creates it with shadcn's defaults." if re.search(r'new\(\)',sig) else "Creates it. Pass a stable `key` so state and focus survive rebuilds." if 'key' in sig else "Creates it with the given arguments."
    if n=='build' and 'layer' in sig: return "Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place."
    if n in GENERIC: return GENERIC[n]
    if n.startswith('on_'): return f"Handler for `{n[3:].replace('_',' ')}`. Receives the app state."
    return f"Sets `{n}`."

def clean(t): return t.replace('|','\\|')
def link_moddoc(lines):
    t='\n'.join(lines).strip()
    t=re.sub(r'ref/ui/apps/v4/registry/new-york-v4/ui/([\w-]+)\.tsx',r'shadcn\'s `\1.tsx`',t)
    t=re.sub(r'\[`?([^\]`]+)`?\]\(crate::[^)]*\)',r'`\1`',t); t=re.sub(r'\[`([^`\]]+)`\]',r'`\1`',t)
    return t
copied=set()
index=[]
blocks=[]
for f in sorted(os.listdir(C)):
    n=f[:-3]
    if not f.endswith('.rs') or n in SKIP: continue
    moddoc,items=parse(f'{C}/{f}')
    types=[x for x in items if x['kind'] in('struct','enum','type')]
    main=camel(n)
    order=sorted(types,key=lambda x:(x['name']!=main,))
    use=find_usage([x['name'] for x in order if x['kind']=='struct'])
    slug=n.replace('_','-')
    intro=moddoc[0] if moddoc else ''
    md=[f'# {title(n)}','']
    md.append(f'Rust port of the shadcn/ui {title(n)}. Source: [`{f}`](../../{C}/{f}).'); md.append('')
    scene=None
    if use:
        scene=fn_scene.get(use[2]) or file_scene.get(use[1])
        if n=='alert': scene='display'
    if n.startswith('chart'): scene='chart'
    if n=='sidebar': scene='sidebar'
    if n=='sonner': scene='sonner'
    if scene:
        for kind,name in (('light-rune',scene),):
            src=f'preview/compare/{scene}-light-rune.png'; dst=f'{IMG}/{scene}.png'
            if os.path.exists(src):
                if scene not in copied: shutil.copy(src,dst); copied.add(scene)
                tall=scene in('buttons','forms','inputs','display','controls','layout','blocks','popups')
                md+= [f'![{title(n)}](../screenshots/scenes/{scene}.png)','', (f'_Shown in the `{scene}` gallery scene (full page, click to open)._' if tall else f'_The `{scene}` gallery scene, light theme._'),'']
    srcp=f'docs/src/{slug}.md'
    if os.path.exists(srcp):
        t=open(srcp).read().rstrip()
        desc,_,rest=t.partition('\n## ')
        md.insert(2,desc.strip()+'\n')
        md+=['## '+rest,''] if rest else []
        for k,b in enumerate(re.findall(r'```rust\n(.*?)```',t,re.S)): blocks.append((slug,k,b))
    else:
        ex=reexp.get(n,[])
        md+=['## Import','','```rust',f'use shadcn_rune::components::{{{", ".join(sorted(ex))}}};' if ex else '// see components/mod.rs','```','']
        if use: md+=['## Usage','','From the gallery (`examples/gallery/src/'+use[1]+'`):','','```rust',reindent(use[0]),'```','']
    # the first paragraph is the "ported from" line, which can wrap over several lines
    rest=moddoc[moddoc.index('')+1:] if '' in moddoc else moddoc[1:]
    body=link_moddoc(rest)
    if body: md+=['## Differences from React','',body,'']
    md+=['## API reference','']
    if not items: md+=['_No public items._','']
    for it in order+[x for x in items if x['kind']=='fn']:
        if it['kind']=='fn':
            continue
        md+=[f'### `{it["name"]}`','']
        if it['doc']: md+=[link_moddoc(it['doc']),'']
        if it['kind']=='enum' and it['variants']: md+=['Variants: '+', '.join(f'`{v}`' for v in it['variants'])+'.','']
        if it['methods']:
            md+=['| Method | Description |','|---|---|']
            for m in it['methods']: md.append(f'| `{clean(short(m["sig"]))}` | {clean(describe(m,it["name"]))} |')
            md.append('')
    fns=[x for x in items if x['kind']=='fn']
    if fns:
        md+=['### Functions','','| Function | Description |','|---|---|']
        for m in fns: md.append(f'| `{clean(short(m["sig"]))}` | {clean(describe(m,""))} |')
        md.append('')
    open(f'{OUT}/{slug}.md','w').write('\n'.join(md).rstrip()+'\n')
    index.append((n,slug,first(moddoc[:1]) ))
print(len(index),'docs;',len(copied),'images', 'no usage:',[n for n,_,_ in index if not os.path.exists(f'{OUT}/{n.replace("_","-")}.md')])

idx=['# Component docs','','New here? Start with [Getting started](getting-started.md).','','One page per component. Each has a screenshot, the import, a usage snippet taken from the gallery app, notes on how the port differs from the React version, and the full API.','','| Component |','|---|']
for n,slug,_ in index: idx.append(f'| [{title(n)}](components/{slug}.md) |')
open('docs/README.md','w').write('\n'.join(idx)+'\n')

# non-component pages
shutil.copy('docs/src/getting-started.md','docs/getting-started.md')
for k,b in enumerate(re.findall(r'```rust\n(.*?)```',open('docs/src/getting-started.md').read(),re.S)): blocks.append(('getting-started',k,b))
# compile-check every rust block in docs/src
t=['//! Generated by scripts/gen-docs.py: every ```rust block in docs/src/*.md, compiled and built.','#![allow(unused, clippy::all)]','','use shadcn_rune::{Theme, icons};','use rune::{El, col, row, text, TextEdit};','use shadcn_rune::components::{Date, DateRange};','']
t+=['pub struct State { pub count: u32, pub on: bool, pub open: bool, pub value: String, pub tab: String, pub index: usize, pub text: TextEdit, pub query: TextEdit, pub name: TextEdit, pub email: TextEdit, pub message: TextEdit, pub search: TextEdit, pub num: f32, pub pick: Option<String>, pub month: Date, pub day: Option<Date>, pub range: DateRange, pub at: Option<(f32, f32)>, pub list: Vec<String>, pub sizes: Vec<f32>, pub sizes2: Vec<f32>, pub due: f32 }','']
for slug,k,b in blocks:
    uses=re.findall(r'^use [^;]*;',b,re.M)
    code=re.sub(r'^use [^;]*;\n?','',b,flags=re.M)
    mod=f'{slug.replace("-","_")}_{k}'
    t+=[f'mod {mod} {{','    use super::*;']+['    '+u.replace('\n','\n    ') for u in uses]+['    pub fn f(theme: &Theme, layer: &mut Vec<El>, state: &State) {','        let _ = {']+['            '+l for l in code.split('\n')]+['        };','    }','}','']
t+=['#[test]','fn docs_snippets_build() {','    let theme = Theme::light();','    let mut layer = Vec::new();','    let state = State { count: 0, on: false, open: false, value: String::new(), tab: String::new(), index: 0, text: TextEdit::new(""), query: TextEdit::new(""), name: TextEdit::new(""), email: TextEdit::new(""), message: TextEdit::new(""), search: TextEdit::new(""), num: 0.0, pick: None, month: Date::new(2026, 11, 1), day: None, range: DateRange::default(), at: None, list: Vec::new(), sizes: Vec::new(), sizes2: Vec::new(), due: 0.0 };']
for slug,k,b in blocks: t.append(f'    {slug.replace("-","_")}_{k}::f(&theme, &mut layer, &state);')
t.append('}')
open('crates/shadcn-rune/tests/docs.rs','w').write('\n'.join(t)+'\n')
print(len(blocks),'rust blocks')

# ---- docs site data: examples/site/src/pages.rs (pages as blocks, snippets as live previews)
def rs(s): return 'r####"'+s+'"####'
def inline(t):
    t=re.sub(r'\[([^\]]+)\]\([^)]*\)',r'\1',t); plain=[];spans=[];pos=0
    for part in re.split(r'(`[^`]+`)',t):
        if part.startswith('`') and part.endswith('`') and len(part)>1:
            part=part[1:-1]; spans.append((pos,pos+len(part.encode()),0))
        plain.append(part); pos+=len(part.encode())
    return ''.join(plain),spans
def blocks_of(md,slug):
    lines=md.split('\n'); i=0; out=[]; title=slug; api=False; first=True; ex=0; mods=[]
    while i<len(lines):
        l=lines[i]
        if l.startswith('# ') and not out: title=l[2:].strip(); i+=1; continue
        if l.startswith('## '):
            h=l[3:].strip(); api=h.startswith(('API','Differences')) or api
            out.append(f'Block::H2({rs(h)})'); i+=1; continue
        if l.startswith('### '): out.append(f'Block::H3({rs(l[4:].strip().strip("`"))})'); i+=1; continue
        if l.startswith('```'):
            lang=l[3:].strip(); j=i+1; code=[]
            while not lines[j].startswith('```'): code.append(lines[j]); j+=1
            code='\n'.join(code)
            if lang=='rust' and not api:
                uses=re.findall(r'^use [^;]*;',code,re.M); body=re.sub(r'^use [^;]*;\n?','',code,flags=re.M)
                name=f'ex_{slug.replace("-","_")}_{ex}'; ex+=1
                # Each example gets its own state (see Per in the site), so examples on a page stay independent.
                body=body if 'struct State' in body else re.sub(r'\b(s|state)\.(open|on|index|value|tab|count|num|pick|text|query|name|email|message|search|month|day|range|at|list|sizes|sizes2|due)\b(?!\()',lambda m:f'{m.group(1)}.{m.group(2)}[{EXN[0]}]',body); EXN[0]+=1
                # A sidebar is `h-full`: in the preview's auto-height box it would collapse to nothing, so the first example gets a height.
                if slug=='sidebar' and name.endswith('_0'): body='rune::col().h(320.0).child({\n'+body+'\n})'
                mods.append(f'mod {name} {{\n    use super::*;\n'+''.join('    '+u.replace('\n','\n    ')+'\n' for u in uses)+f'    pub fn f(theme: &Theme, layer: &mut Vec<El>, state: &State) -> Option<El> {{\n        Preview::preview({{\n{body}\n        }})\n    }}\n}}\n')
                out.append(f'Block::Example({rs(code)}, {name}::f)')
            else: out.append(f'Block::Code({rs(code)})')
            i=j+1; continue
        if l.startswith('|'):
            rows=[]
            while i<len(lines) and lines[i].startswith('|'):
                cells=[c.strip() for c in re.split(r'(?<!\\)\|',lines[i].strip().strip('|'))]; rows.append([c.replace('\\|','|').replace('`','') for c in cells]); i+=1
            head,body=rows[0],[r for r in rows[2:]]
            out.append('Block::Table(&['+','.join(rs(c) for c in head)+'], &['+','.join('&['+','.join(rs(c) for c in r)+']' for r in body)+'])'); continue
        if l.startswith('![') or (l.startswith('_') and l.endswith('_')) or not l.strip(): i+=1; continue
        para=[]
        while i<len(lines) and lines[i].strip() and not lines[i].startswith(('#','```','|','![')): para.append(lines[i].strip()); i+=1
        text,spans=inline(' '.join(para))
        if first and slug!='getting-started': out.append(f'Block::Lead({rs(text)}, &{spans!r})'.replace('(','(',1)); first=False
        else: out.append(f'Block::P({rs(text)}, &{spans!r})')
    return title,out,mods
EXN=[0]
pages=[];allmods=[]
for n,slug,_ in sorted(index,key=lambda x:x[1]):
    t,b,m=blocks_of(open(f'docs/components/{slug}.md').read(),slug); allmods+=m
    pages.append((slug,title(n),'Components',b))
t,b,m=blocks_of(open('docs/getting-started.md').read(),'getting-started'); allmods+=m
pages.insert(0,('getting-started','Getting started','Get started',b))
g=['// Generated by scripts/gen-docs.py from docs/. Do not edit.','#![allow(unused, clippy::all)]','','use rune::{El, col, row, text, TextEdit};','use shadcn_rune::{Theme, icons};','use shadcn_rune::components::{Date, DateRange};','','use crate::page::{Block, Page, Preview};','use crate::State;','']
g+=allmods
g.append(f'pub const EXAMPLES: usize = {EXN[0]};')
g.append('pub static PAGES: &[Page] = &[')
for slug,t,grp,b in pages: g.append(f'    Page {{ slug: {rs(slug)}, title: {rs(t)}, group: {rs(grp)}, blocks: &[\n        '+',\n        '.join(b)+',\n    ] },')
g.append('];')
g+=['','use crate::Route;','']
names=[('home','Route::Home'),('components','Route::Components')]+[(sl,f'Route::Doc({i})') for i,(sl,_,_,_) in enumerate(pages)]
for n,r in names: g.append(f'fn scene_{n.replace("-","_")}(s: &mut State) {{ s.route = {r}; }}')
g.append('/// Every page as a headless scene: `--scene button`.')
g.append('pub static SCENES: &[(&str, fn(&mut State))] = &[')
g+=[f'    ({rs(n)}, scene_{n.replace("-","_")}),' for n,_ in names]
g+=['    ("search", crate::scene_search),','    ("nav", crate::scene_menu),','];']
os.makedirs('examples/site/src',exist_ok=True)
open('examples/site/src/pages.rs','w').write('\n'.join(g)+'\n')
print('site pages:',len(pages))
