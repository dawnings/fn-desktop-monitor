async function cameraPanel(body){
 const cfg=await api('config')
 if(page!=='monitor')return
 const prefs=card(body,'screen','分屏与轮巡')
 const layout=node(prefs,'select')
 for(const n of [1,4,6,8,9,16])layout.add(new Option(n+' 分屏',n,false,n===cfg.layout))
 const field=(el,title,value,type='text')=>{
  const x=node(node(el,'label',null,title),'input')
  x.type=type;x.autocomplete='off';x.value=value
  return x
 }
 const seconds=field(prefs,'轮巡秒数（0 关闭）',cfg.seconds,'number')
 const rows=new Set()
 const preview=card(body,'live','实时预览')
 const canvas=node(preview,'canvas')
 canvas.width=320;canvas.height=180;canvas.hidden=true
 const info=node(preview,'p',null,'点击已保存的视频源进行预览')
 let active=''
 async function watch(c){
  active=active===c.id?'':c.id
  canvas.hidden=true;info.textContent=active?c.name+' · 正在连接':'预览已停止'
  const ctx=canvas.getContext('2d')
  const tick=async()=>{
   if(active!==c.id||!body.isConnected)return
   if(!document.hidden)try{
    const {frame}=await api('config',{id:c.id})
    if(active!==c.id)return
    if(frame){
     const raw=atob(frame),im=ctx.createImageData(320,180)
     for(let i=0,j=0;i<raw.length;i+=3,j+=4){
      im.data[j]=raw.charCodeAt(i);im.data[j+1]=raw.charCodeAt(i+1);im.data[j+2]=raw.charCodeAt(i+2);im.data[j+3]=255
     }
     ctx.putImageData(im,0,0);canvas.hidden=false;info.textContent=c.name+' · 子码流优先'
    }else{canvas.hidden=true;info.textContent=c.name+' · 正在连接或重试'}
   }catch{canvas.hidden=true;info.textContent='预览不可用'}
   setTimeout(tick,300)
  }
  tick()
 }
 const order=card(body,'apps','画面位置')
 const groupList=node(order,'select')
 const board=node(order,'div','slotGrid')
 let chosen=null
 function draw(){
  const all=Array.from(rows),names=[...new Set(all.map(r=>r().group))]
  const g=groupList.value
  groupList.replaceChildren()
  for(const x of names)groupList.add(new Option(x,x,false,x===g))
  board.replaceChildren()
  const n=+layout.value
  board.dataset.cols=n===1?1:n===4?2:n===6||n===9?3:4
  for(let i=1;i<=n;i++){
   const row=all.find(r=>r().group===groupList.value&&r().slot===i)
   const tile=node(board,'button',chosen&&chosen===row?'selected':'',i+' '+(row?.().name||'空位'))
   tile.draggable=!!row
   tile.ondragstart=()=>{chosen=row}
   tile.ondragover=e=>e.preventDefault()
   tile.ondrop=tile.onclick=e=>{
    e.preventDefault()
    if(!chosen){chosen=row;draw();return}
    if(chosen().group===groupList.value){if(row)row.slot.value=chosen().slot;chosen.slot.value=i}
    chosen=null;draw()
   }
  }
 }
 groupList.onchange=layout.onchange=()=>{chosen=null;draw()}
 node(order,'small',null,'拖动画面，或依次点击两个位置进行交换。')
 const list=node(body,'div')
 function add(c){
  const el=card(list,'live','视频源')
  const name=field(el,'名称',c.name),group=field(el,'分组',c.group),slot=field(el,'位置（从 1 开始）',c.slot,'number')
  const main=field(el,'主码流 RTSP','','password'),sub=field(el,'子码流 RTSP','','password')
  main.placeholder=c.saved?'已保存，留空沿用':'rtsp://…'
  sub.placeholder=c.hasSub?'已保存，输入 - 移除':'可选'
  const read=()=>({name:name.value,group:group.value,slot:+slot.value,main:main.value,sub:sub.value,id:c.id})
  read.slot=slot;rows.add(read);draw()
  name.onchange=group.onchange=slot.onchange=draw
  if(c.saved)node(el,'button',null,'预览或停止').onclick=()=>watch(c)
  node(el,'button',null,'移除').onclick=async()=>{if(await ask('移除这一路视频源？保存后生效')){rows.delete(read);el.remove();chosen=null;draw()}}
 }
 cfg.cameras.forEach(add);draw()
 node(body,'button',null,'添加视频源').onclick=()=>add({name:'',group:'默认',slot:1})
 const result=node(body,'p')
 node(body,'button','primary','保存设置').onclick=async()=>{
  try{await api('config',{layout:+layout.value,seconds:+seconds.value,cameras:Array.from(rows,f=>f())})
   show('monitor');warn('已保存，重新打开肥牛监控后生效')
  }catch{result.textContent='请检查 RTSP 地址、名称、分组和位置。同组位置不能重复，轮巡间隔为 0 或 3 至 3600 秒。'}
 }
}
cameraPanel(body).catch(offline)
