// Conversas de mentira, para olhar sem conta. Mesmas funções da conexão de verdade.
let tela=()=>{},n=0;
const agora=()=>Math.floor(Date.now()/1000);
const c=(id,nome,naoLidas,min,falas,extra={})=>({id,nome,naoLidas,hora:agora()-min*60,mensagens:falas.map(([eu,texto,autor,nome],i)=>({chat:id,id:id+i,eu:!!eu,autor:autor||id,nome,tipo:'texto',texto,hora:agora()-min*60-(falas.length-1-i)*70,nivel:eu?4:0})),...extra});
export async function ligar(f){
  tela=(t,d)=>f(t,JSON.stringify(d));
  tela('conectado',{});
  tela('historico',{progresso:100,conversas:[
    c('mae','Mãe',1,2,[[0,'Filho, já almoçou?'],[1,'Já, mãe. Tinha pão de queijo'],[0,'Isso não é almoço'],[1,'É sim, comi *seis*'],[0,'Vai chover, leva o casaco, viu?']],{fixada:true}),
    c('fut@g.us','Futebol de quinta',3,18,[[0,'Quem vai hoje?','rafa','Rafa'],[1,'Tô dentro'],[0,'Levo a bola','bia','Bia'],[0,'Falta um no gol','rafa','Rafa'],[0,'Eu não vou no gol de novo não','caio','Caio']]),
    c('bia','Bia',0,65,[[0,'Achei aquele lugar do pastel'],[1,'Qual?'],[0,'O da feira, do lado do caldo de cana'],[1,'Sábado então']]),
    c('padaria','Padaria da Lú',0,190,[[1,'Bom dia! Ainda tem broa?'],[0,'Tem sim, acabou de sair'],[1,'Separa duas, por favor']]),
    c('tio','Tio Zé',0,1500,[[0,'Bom dia família'],[1,'Bom dia, tio']])]});
  tela('reacao',{chat:'mae',id:'mae3',autor:'mae',emoji:'😂'});
  tela('reacao',{chat:'fut@g.us',id:'fut@g.us2',autor:'rafa',emoji:'👍'});
}
const falas=['Tá bom, meu bem','Leva o casaco mesmo assim','Kkkkk','Já comeu fruta hoje?'];
export async function enviar(chat){
  const id='d'+ ++n;
  setTimeout(()=>tela('recibo',{chat,ids:[id],nivel:3}),700);
  setTimeout(()=>tela('mensagem',{chat,id:'r'+n,eu:false,autor:chat,tipo:'texto',texto:falas[n%falas.length],hora:agora()}),1300);
  return id;
}
export async function baixar(){throw 'demonstração'}
export async function ler(){}
export async function foto_de(){}
export async function sair(){tela('fim',{})}
