// A tela do ZapZap Lite Web. A conexão vem de zapzap_web.js (Rust) ou de demo.js.
const $=id=>document.getElementById(id),raiz=document.documentElement;
const el=(tag,classe,texto)=>{const e=document.createElement(tag);if(classe)e.className=classe;if(texto!=null)e.textContent=texto;return e};
const icone=d=>`<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const pequeno=d=>icone(d).replace('width="20" height="20"','width="16" height="16"');
const I={visual:'<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',sair:'<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9"/>',voltar:'<path d="m15 18-6-6 6-6"/>',manda:'<path d="M12 19V5M5 12l7-7 7 7"/>',fecha:'<path d="M18 6 6 18M6 6l12 12"/>'};
$('abre-visual').innerHTML=icone(I.visual);$('sair').innerHTML=icone(I.sair);$('voltar').innerHTML=icone(I.voltar);$('fecha-ver').innerHTML=icone(I.fecha);document.querySelector('.manda').innerHTML=icone(I.manda);
const MARCA=['<circle cx="12" cy="12" r="8"/><path d="M12 8v4l2 2"/>','<path d="m5 12 5 5L20 7"/>','<path d="m2 12 5 5L17 7M12 16l1 1L23 7"/>'];

// ---- visual, guardado só neste navegador ----
const CORES={Mar:['#15191b','#1b5060','#2e9cbf','#eef3f5','#bfe3ee','#1c7c99'],Manga:['#1c1917','#75371b','#ff6a2b','#f7f1ec','#ffd3bd','#b8430f'],Mata:['#171a16','#335529','#5fa653','#f0f4ee','#c9e5c1','#3a7a2f'],Goiaba:['#1c1718','#733640','#ea6478','#f7eff0','#fbcfd5','#b5364a'],Pedra:['#171717','#454342','#aaa6a4','#f1f0ef','#dcd8d5','#625d5a']};
const GRUPOS={modo:[['Escuro','escuro'],['Claro','claro']],cor:Object.keys(CORES).map(c=>[c,c]),fundo:[['Liso','liso'],['Calçadão','calcadao'],['Cobogó','cobogo'],['Zigue-zague','zigue-zague']],balao:[['Redondo','18px'],['Suave','10px'],['Reto','3px']]};
const TITULOS={modo:'Modo',cor:'Cor',fundo:'Fundo',balao:'Balões'};
const visual={modo:'escuro',cor:'Mar',fundo:'liso',balao:'18px'};
try{const v=JSON.parse(localStorage.getItem('zz-visual')||'{}');for(const k in visual)if(GRUPOS[k].some(o=>o[1]===v[k]))visual[k]=v[k]}catch{}
function pintar(){
  raiz.dataset.modo=visual.modo;raiz.dataset.fundo=visual.fundo;
  const c=CORES[visual.cor].slice(visual.modo==='claro'?3:0);
  for(const [n,v] of [['--papo',c[0]],['--meu',c[1]],['--cor',c[2]],['--r',visual.balao]])raiz.style.setProperty(n,v);
  for(const b of $('visual').querySelectorAll('button'))b.setAttribute('aria-pressed',visual[b.dataset.g]===b.dataset.v);
}
for(const g in GRUPOS){const d=el('div');d.append(el('span','',TITULOS[g]));
  for(const [nome,valor] of GRUPOS[g]){const b=el('button','',g==='cor'?null:nome);b.type='button';b.dataset.g=g;b.dataset.v=valor;
    if(g==='cor'){b.className='c';b.style.setProperty('--k',CORES[valor][2]);b.title=nome;b.setAttribute('aria-label',nome)}
    b.onclick=()=>{visual[g]=valor;try{localStorage.setItem('zz-visual',JSON.stringify(visual))}catch{}pintar()};d.append(b)}
  $('visual').append(d)}
$('abre-visual').onclick=()=>{const a=$('visual').hidden;$('visual').hidden=!a;$('abre-visual').setAttribute('aria-expanded',a)};
pintar();

// ---- dados, só na memória desta aba ----
let motor=null,ligado=false,sincronizou=false,aberto=null,filtro='todas';
const conversas=new Map(),nomes=new Map(),fotos=new Map(),arquivos=new Map(),rascunhos=new Map();
const grupo=id=>id.endsWith('@g.us');
function numero(id){const n=id.split('@')[0];if(!/^\d+$/.test(n)||id.endsWith('@lid'))return 'Contato';const b=n.match(/^55(\d\d)(\d{4,5})(\d{4})$/);return b?`+55 ${b[1]} ${b[2]}-${b[3]}`:'+'+n}
const nomePessoa=(id,reserva)=>{const n=nomes.get(id);return n?.agenda||n?.perfil||reserva||numero(id)};
const nomeDe=c=>nomes.get(c.id)?.agenda||c.nome||(grupo(c.id)?'Grupo':nomePessoa(c.id));
function conversa(id){let c=conversas.get(id);if(!c){c={id,nome:null,naoLidas:0,hora:0,msgs:[],lidas:new Set()};conversas.set(id,c)}return c}
function guardar(c,m){
  if(c.msgs.some(x=>x.id===m.id))return false;
  m.reacoes=new Map();
  let i=c.msgs.length;while(i&&c.msgs[i-1].hora>m.hora)i--;
  c.msgs.splice(i,0,m);c.hora=Math.max(c.hora,m.hora);return true;
}
const acha=(chat,id)=>conversas.get(chat)?.msgs.find(m=>m.id===id);

// ---- o que chega da conexão ----
const chega={
  qr(d){$('qr').innerHTML=d.svg;$('qr').hidden=false;$('espera').hidden=true;estado('O QR se renova sozinho')},
  lido(){$('qr').hidden=true;$('espera').hidden=false;$('gerar').hidden=true;estado('QR lido. Entrando')},
  conectado(){ligado=true;$('entrada').hidden=true;$('app').hidden=false;faixa(sincronizou?'':'Trazendo suas conversas do celular');desenharLista();
    setTimeout(()=>{if(!sincronizou&&ligado)faixa('O celular ainda está mandando as conversas. As mensagens novas já aparecem aqui')},25000)},
  caiu(){if(ligado)faixa('Sem conexão. Tentando de novo')},
  'outra-aba'(){faixa('Esta sessão foi aberta em outro lugar')},
  saiu(){estado('O celular desconectou este aparelho')},
  contato(d){const n=nomes.get(d.id)||{};n[d.agenda?'agenda':'perfil']=d.nome;nomes.set(d.id,n);redesenhar()},
  historico(d){
    sincronizou=true;
    for(const h of d.conversas){const c=conversa(h.id);c.nome=h.nome||c.nome;c.hora=Math.max(c.hora,h.hora);c.fixada=h.fixada;c.soLer=h.soLer;c.naoLidas=Math.max(c.naoLidas,h.naoLidas);
      for(const m of h.mensagens){m.nivel=m.eu?Math.min(3,Math.max(1,(m.nivel??2)-1)):0;guardar(c,m)}}
    faixa(d.progresso!=null&&d.progresso<100?`Trazendo suas conversas: ${d.progresso}%`:'');
    if(aberto&&d.conversas.some(h=>h.id===aberto))desenharPapo();redesenhar();
  },
  mensagem(m){
    const c=conversa(m.chat);if(m.nome&&!m.eu){const n=nomes.get(m.autor)||{};n.perfil=m.nome;nomes.set(m.autor,n)}
    m.nivel=m.eu?1:0;if(!guardar(c,m))return;
    if(m.eu)c.naoLidas=0;else c.naoLidas++;
    if(aberto===c.id){const fim=noFim();desenharPapo(m.id);if(fim||m.eu)descer();marcarLidas()}
    redesenhar();
  },
  recibo(d){const c=conversas.get(d.chat);if(!c)return;
    if(d.nivel===0){c.naoLidas=0;for(const m of c.msgs)if(!m.eu)c.lidas.add(m.id)}
    else for(const id of d.ids){const m=acha(d.chat,id);if(m?.eu)m.nivel=Math.max(m.nivel,grupo(d.chat)?Math.min(d.nivel,2):d.nivel)}
    if(aberto===d.chat)desenharPapo();redesenhar()},
  reacao(d){const m=acha(d.chat,d.id);if(!m)return;if(d.emoji)m.reacoes.set(d.autor,d.emoji);else m.reacoes.delete(d.autor);if(aberto===d.chat)desenharPapo()},
  apagada(d){const m=acha(d.chat,d.id);if(!m||(!grupo(d.chat)&&m.autor!==d.autor))return;m.tipo='aviso';m.texto='Mensagem apagada';m.reacoes.clear();soltar(d.chat,d.id);if(aberto===d.chat)desenharPapo();redesenhar()},
  editada(d){const m=acha(d.chat,d.id);if(!m||m.autor!==d.autor)return;m.texto=d.texto;m.editada=true;if(aberto===d.chat)desenharPapo();redesenhar()},
  fim(){
    const era=ligado;ligado=false;sincronizou=false;aberto=null;
    for(const u of arquivos.values())if(u?.url)URL.revokeObjectURL(u.url);
    for(const x of [conversas,nomes,fotos,arquivos,rascunhos])x.clear();
    $('mensagens').replaceChildren();$('lista').replaceChildren();$('aberta').hidden=true;$('vazio').hidden=false;$('app').classList.remove('lendo');$('campo').value='';$('busca').value='';document.title='ZapZap Lite Web';
    $('app').hidden=true;$('entrada').hidden=false;$('qr').hidden=true;$('qr').replaceChildren();$('espera').hidden=false;$('olhar').hidden=false;$('gerar').hidden=false;$('gerar').disabled=false;$('gerar').textContent='Mostrar outro QR';
    estado(era?'Você saiu da conta':'O QR venceu');
  }};
const estado=t=>{$('estado').textContent=t};
const faixa=t=>{$('faixa').textContent=t;$('faixa').hidden=!t};
const receber=(tipo,json)=>chega[tipo]?.(JSON.parse(json));

$('gerar').onclick=async()=>{
  $('gerar').disabled=true;$('olhar').hidden=true;estado('Conectando no WhatsApp');
  try{const m=await import('./zapzap_web.js');await m.default();motor=m;await m.ligar(receber)}
  catch(e){console.error(e);if(ligado)chega.fim();estado('Não deu para conectar. Confira a internet e tente de novo');$('gerar').disabled=false;$('olhar').hidden=false}
};
$('olhar').onclick=async()=>{motor=await import('./demo.js');await motor.ligar(receber);faixa('Demonstração, com conversas de mentira')};
$('sair').onclick=()=>{if(!confirm('Desconectar este navegador? Para voltar, será preciso ler o QR de novo.'))return;faixa('Desconectando');motor.sair()};
addEventListener('beforeunload',e=>{if(ligado&&motor?.default)e.preventDefault()});

// ---- lista ----
const hhmm=t=>new Date(t*1000).toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'});
const diaDe=t=>new Date(t*1000).toDateString();
function quando(t,longo){const d=new Date(t*1000),hoje=new Date(),dias=Math.round((new Date(hoje.toDateString())-new Date(d.toDateString()))/864e5);
  if(dias<=0)return longo?'Hoje':hhmm(t);if(dias===1)return 'Ontem';if(dias<7){const s=d.toLocaleDateString('pt-BR',{weekday:'long'});return s[0].toUpperCase()+s.slice(1)}return d.toLocaleDateString('pt-BR')}
const TONS=['#ffcfb1','#bfe3ee','#c9e5c1','#fbcfd5','#d9ccf2','#f3e2a0'];
const filaFotos=[];let buscando=false;
function avatar(id,nome){
  const a=el('span','av',[...nome.replace(/[^\p{L}\p{N}]/gu,'')][0]?.toUpperCase()||'?');a.setAttribute('aria-hidden','true');
  let h=0;for(const x of id)h=h*31+x.charCodeAt(0)>>>0;a.style.setProperty('--k',TONS[h%TONS.length]);
  const f=fotos.get(id);if(f){const i=new Image();i.alt='';i.onerror=()=>i.remove();i.onload=()=>a.replaceChildren(i);i.src=f}
  else if(f===undefined){fotos.set(id,null);filaFotos.push(id);buscarFotos()}
  return a}
// Uma foto por vez, com folga, para não encher o WhatsApp de pedidos.
async function buscarFotos(){if(buscando)return;buscando=true;
  while(filaFotos.length&&motor){const id=filaFotos.shift();try{const u=await motor.foto_de(id);if(u&&/^https:\/\/[\w.-]+\.whatsapp\.net\//.test(u)){fotos.set(id,u);redesenhar();if(id===aberto)cabeca()}}catch{}await new Promise(r=>setTimeout(r,500))}
  buscando=false}
const ROTULO={foto:'Foto',video:'Vídeo',audio:'Áudio',figurinha:'Figurinha',documento:'Documento'};
function previa(c){const m=c.msgs.at(-1);if(!m)return '';const t=m.texto||m.nome_arquivo||ROTULO[m.tipo]||'';return (m.eu?'Você: ':grupo(c.id)?nomePessoa(m.autor,m.nome).split(' ')[0]+': ':'')+(m.texto&&ROTULO[m.tipo]?ROTULO[m.tipo]+': ':'')+t.replace(/\s+/g,' ')}
const FILTROS=[['todas','Todas'],['novas','Não lidas'],['grupos','Grupos']];
for(const [v,t] of FILTROS){const b=el('button','',t);b.type='button';b.setAttribute('aria-pressed',v===filtro);b.onclick=()=>{filtro=v;for(const o of $('filtros').children)o.setAttribute('aria-pressed',o===b);desenharLista()};$('filtros').append(b)}
let marcado=0;const redesenhar=()=>{if(!marcado)marcado=requestAnimationFrame(()=>{marcado=0;desenharLista()})};
$('busca').oninput=()=>desenharLista();
function desenharLista(){
  if(!ligado)return;
  const liso=s=>s.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase(),q=liso($('busca').value.trim());
  const cs=[...conversas.values()].filter(c=>(filtro!=='novas'||c.naoLidas||c.id===aberto)&&(filtro!=='grupos'||grupo(c.id))&&(!q||liso(nomeDe(c)).includes(q)));
  cs.sort((a,b)=>(b.fixada?1:0)-(a.fixada?1:0)||b.hora-a.hora);
  const foco=document.activeElement?.dataset?.id;
  $('lista').replaceChildren(...cs.slice(0,200).map(c=>{
    const li=el('li'),b=el('button'),d=el('span'),l1=el('span','l'),l2=el('span','l pre'),nome=nomeDe(c);b.type='button';b.dataset.id=c.id;
    l1.append(el('strong','',nome),el('time','',c.hora?quando(c.hora):''));l2.append(el('span','',previa(c)));
    if(c.naoLidas){const n=el('b','',c.naoLidas>99?'99+':c.naoLidas);n.setAttribute('aria-label',c.naoLidas+' não lidas');l2.append(n)}
    d.append(l1,l2);b.append(avatar(c.id,nome),d);if(c.id===aberto)b.setAttribute('aria-current','true');b.onclick=()=>abrir(c.id);li.append(b);return li}));
  if(!cs.length&&conversas.size)$('lista').append(el('li','nada',q?'Nenhuma conversa com esse nome':'Nada por aqui'));
  if(foco)[...$('lista').querySelectorAll('button')].find(b=>b.dataset.id===foco)?.focus({preventScroll:true});
  const t=[...conversas.values()].filter(c=>c.naoLidas).length;document.title=(t?`(${t}) `:'')+'ZapZap Lite Web';
}

// ---- conversa ----
const noFim=()=>{const m=$('mensagens');return m.scrollHeight-m.scrollTop-m.clientHeight<80};
const descer=()=>{const m=$('mensagens');m.scrollTop=m.scrollHeight};
function cabeca(){const c=conversas.get(aberto);if(!c)return;$('cab-nome').textContent=nomeDe(c);$('cab-foto').replaceChildren(avatar(c.id,nomeDe(c)));$('cab-info').textContent=grupo(c.id)?'Grupo':''}
function abrir(id){
  if(aberto)rascunhos.set(aberto,$('campo').value);
  aberto=id;const c=conversas.get(id);$('vazio').hidden=true;$('aberta').hidden=false;$('app').classList.add('lendo');
  $('campo').value=rascunhos.get(id)||'';$('campo').disabled=!!c.soLer;$('campo').placeholder=c.soLer?'Só administradores podem enviar aqui':'Digite uma mensagem';crescer();
  cabeca();desenharPapo();descer();marcarLidas();desenharLista();if(matchMedia('(min-width:761px)').matches)$('campo').focus();
}
$('voltar').onclick=()=>{rascunhos.set(aberto,$('campo').value);aberto=null;$('app').classList.remove('lendo');$('aberta').hidden=true;$('vazio').hidden=false;desenharLista()};
// Só conta como lida com a aba na frente.
function marcarLidas(){
  const c=conversas.get(aberto);if(!c||!c.naoLidas||document.hidden||!document.hasFocus())return;
  const novas=c.msgs.filter(m=>!m.eu&&!c.lidas.has(m.id)).slice(-c.naoLidas),por=new Map();c.naoLidas=0;
  for(const m of novas){c.lidas.add(m.id);por.set(m.autor,[...(por.get(m.autor)||[]),m.id])}
  for(const [autor,ids] of por)motor.ler(c.id,autor,ids).catch(()=>{});redesenhar();
}
addEventListener('focus',marcarLidas);document.addEventListener('visibilitychange',marcarLidas);

// Texto com *negrito*, _itálico_, ~riscado~, `código` e links. Nunca vira HTML.
function rico(alvo,texto){
  const re=/(https?:\/\/[^\s<>"]+)|(?<![\p{L}\p{N}])([*_~`])(?=\S)([^\n]*?\S)\2(?![\p{L}\p{N}])/gu;let p=0;
  for(const m of texto.matchAll(re)){alvo.append(texto.slice(p,m.index));p=m.index+m[0].length;
    if(m[1]){const a=el('a','',m[1]);a.href=m[1];a.target='_blank';a.rel='noopener noreferrer';alvo.append(a)}
    else{const e=el({'*':'strong','_':'em','~':'s','`':'code'}[m[2]]);if(m[2]==='`')e.textContent=m[3];else rico(e,m[3]);alvo.append(e)}}
  alvo.append(texto.slice(p));
}
const chave=(chat,id)=>chat+'|'+id;
function soltar(chat,id){const a=arquivos.get(chave(chat,id));if(a?.url)URL.revokeObjectURL(a.url);arquivos.delete(chave(chat,id))}
const SEGUROS=/^(image\/(jpeg|png|webp|gif)|video\/(mp4|3gpp)|audio\/(ogg|mpeg|mp4|aac|amr|wav))\b/;
async function pegar(m){
  const k=chave(m.chat,m.id);if(arquivos.has(k))return;arquivos.set(k,{estado:'baixando'});
  try{const [bytes,tipo]=await motor.baixar(m.chat,m.id);arquivos.set(k,{url:URL.createObjectURL(new Blob([bytes],{type:SEGUROS.test(tipo)?tipo:'application/octet-stream'}))})}
  catch{arquivos.set(k,{estado:'falhou'})}
  if(aberto===m.chat){const f=noFim();desenharPapo();if(f)descer()}
}
function midia(b,m){
  const a=arquivos.get(chave(m.chat,m.id));
  if(a?.url){
    if(m.tipo==='foto'){const x=el('button','foto'),i=new Image();x.type='button';x.setAttribute('aria-label','Ampliar foto');i.alt=m.texto||'Foto';i.onload=()=>{if(m.solta)return;m.solta=true;if($('mensagens').scrollHeight-$('mensagens').scrollTop-$('mensagens').clientHeight<440)descer()};i.src=a.url;x.append(i);x.onclick=()=>{$('ver-img').src=a.url;$('ver').showModal()};return b.append(x)}
    if(m.tipo==='figurinha'){const i=new Image();i.alt='Figurinha';i.src=a.url;b.classList.add('fig');return b.append(i)}
    if(m.tipo==='audio'||m.tipo==='video'){const v=el(m.tipo);v.controls=true;v.preload='metadata';v.src=a.url;return b.append(v)}
    const l=el('a','','Salvar '+(m.nome_arquivo||'documento'));l.href=a.url;l.download=m.nome_arquivo||'documento';b.append(l,'\n');return
  }
  const nome=m.tipo==='documento'?(m.nome_arquivo||'documento'):ROTULO[m.tipo].toLowerCase();
  const x=el('button','baixa',a?.estado==='baixando'?'Baixando':a?.estado==='falhou'?`Não deu para abrir (${nome}). Tentar de novo`:`Abrir ${nome}${m.segundos?` (${Math.floor(m.segundos/60)}:${String(m.segundos%60).padStart(2,'0')})`:''}`);
  x.type='button';x.disabled=a?.estado==='baixando';x.onclick=()=>{arquivos.delete(chave(m.chat,m.id));pegar(m);desenharPapo()};b.append(x);if(m.texto)b.append(el('br'));
  if(!a&&(m.tipo==='foto'||m.tipo==='figurinha'))olheiro.observe(b);
}
// Foto e figurinha só baixam quando aparecem na tela.
const olheiro=new IntersectionObserver(es=>{for(const e of es)if(e.isIntersecting){olheiro.unobserve(e.target);const m=acha(aberto,e.target.dataset.id);if(m)pegar(m)}},{root:$('mensagens'),rootMargin:'200px'});
function balao(c,m,antes,nova){
  const junto=antes&&antes.eu===m.eu&&antes.autor===m.autor&&m.hora-antes.hora<300&&diaDe(antes.hora)===diaDe(m.hora);
  const b=el('div','m'+(m.eu?' eu':'')+(junto?' junto':'')+(m.tipo==='aviso'?' aviso':'')+(nova?' nova':''));b.dataset.id=m.id;
  if(grupo(c.id)&&!m.eu&&!junto)b.append(el('span','q',nomePessoa(m.autor,m.nome)));
  if(ROTULO[m.tipo])midia(b,m);
  if(m.texto)rico(b,m.texto);
  const h=el('span','h');if(m.editada)h.append('editada');h.append(el('span','',hhmm(m.hora)));
  if(m.eu){const s=el('span',m.nivel===3?'lida':'');s.innerHTML=pequeno(MARCA[Math.min(m.nivel,2)]);s.setAttribute('role','img');s.setAttribute('aria-label',['Enviando','Enviada','Entregue','Lida'][m.nivel]);h.append(s);if(m.falhou)h.prepend('Não enviada')}
  b.append(h);
  if(m.reacoes.size){const r=el('span','reacoes',[...new Set(m.reacoes.values())].join('')+(m.reacoes.size>1?' '+m.reacoes.size:''));b.append(r);b.classList.add('reagida')}
  return b;
}
function desenharPapo(nova){
  const c=conversas.get(aberto);if(!c)return;const caixa=$('mensagens'),topo=caixa.scrollTop,toca=[...caixa.querySelectorAll('audio,video')].filter(v=>!v.paused||v.currentTime>0);
  // Não derruba um áudio ou vídeo que já começou: leva o mesmo para a tela nova.
  const vivos=new Map(toca.map(v=>[v.closest('.m').dataset.id,v])),tocando=new Set(toca.filter(v=>!v.paused));
  const fora=[];let antes=null;
  for(const m of c.msgs.slice(-300)){if(!antes||diaDe(antes.hora)!==diaDe(m.hora))fora.push(el('div','dia',quando(m.hora,true)));const b=balao(c,m,antes,m.id===nova);const v=vivos.get(m.id);if(v)b.querySelector('audio,video')?.replaceWith(v);fora.push(b);antes=m}
  olheiro.takeRecords();caixa.replaceChildren(...fora);caixa.scrollTop=topo;for(const v of tocando)v.play().catch(()=>{});
}
function crescer(){const c=$('campo');c.style.height='auto';c.style.height=c.scrollHeight+2+'px'}
$('campo').oninput=crescer;
$('campo').onkeydown=e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();$('escrever').requestSubmit()}};
let provisorio=0;
$('escrever').onsubmit=async e=>{
  e.preventDefault();const texto=$('campo').value.trim(),c=conversas.get(aberto);if(!texto||!c||c.soLer)return;
  $('campo').value='';crescer();
  const m={chat:c.id,id:'esperando-'+ ++provisorio,eu:true,autor:'eu',tipo:'texto',texto,hora:Math.floor(Date.now()/1000),nivel:0};
  guardar(c,m);desenharPapo(m.id);descer();redesenhar();
  try{m.id=await motor.enviar(c.id,texto);m.nivel=Math.max(m.nivel,1)}catch{m.falhou=true}
  if(aberto===c.id)desenharPapo();redesenhar();
};
$('fecha-ver').onclick=()=>$('ver').close();$('ver').onclick=e=>{if(e.target===$('ver'))$('ver').close()};
addEventListener('keydown',e=>{if(e.key==='Escape'&&aberto&&!$('ver').open)$('voltar').click()});
