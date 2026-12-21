// DrVelu Tools - browser tool logic. Files never upload.
const $=s=>document.querySelector(s);
const search=$('#search');
if(search){search.addEventListener('input',()=>{const q=search.value.toLowerCase();
document.querySelectorAll('.tool').forEach(c=>c.style.display=c.dataset.name.includes(q)?'':'none');});}

const work=$('#work'); if(work) initTool(work.dataset.kind);
let files=[];
function loadScript(src){return new Promise((res,rej)=>{const s=document.createElement('script');s.src=src;s.onload=res;s.onerror=rej;document.head.appendChild(s);});}
async function pdfLib(){if(!window.PDFLib)await loadScript('https://cdn.jsdelivr.net/npm/pdf-lib@1.17.1/dist/pdf-lib.min.js');return window.PDFLib;}
async function pdfJs(){if(!window.pdfjsLib){await loadScript('https://cdn.jsdelivr.net/npm/pdfjs-dist@3.11.174/build/pdf.min.js');
pdfjsLib.GlobalWorkerOptions.workerSrc='https://cdn.jsdelivr.net/npm/pdfjs-dist@3.11.174/build/pdf.worker.min.js';}return window.pdfjsLib;}
async function zipLib(){if(!window.JSZip)await loadScript('https://cdn.jsdelivr.net/npm/jszip@3.10.1/dist/jszip.min.js');return window.JSZip;}
function out(html){$('#out').innerHTML=html;}
function err(e){out('<p class="err">'+(e.message||e)+'</p>');}
function dl(blob,name){const a=document.createElement('a');a.href=URL.createObjectURL(blob);a.download=name;a.className='btn';a.textContent='Download '+name;out('');$('#out').appendChild(a);}
function imgFromFile(f){return new Promise((res,rej)=>{const i=new Image();i.onload=()=>res(i);i.onerror=rej;i.src=URL.createObjectURL(f);});}
function canvasBlob(c,type,q){return new Promise(r=>c.toBlob(r,type,q));}
async function drawImage(f,w,h,fit){const img=await imgFromFile(f);const c=document.createElement('canvas');c.width=w;c.height=h;const x=c.getContext('2d');
x.fillStyle='#fff';x.fillRect(0,0,w,h);
if(fit==='cover'){const s=Math.max(w/img.width,h/img.height);x.drawImage(img,(w-img.width*s)/2,(h-img.height*s)/2,img.width*s,img.height*s);}
else if(fit==='contain'){const s=Math.min(w/img.width,h/img.height);x.drawImage(img,(w-img.width*s)/2,(h-img.height*s)/2,img.width*s,img.height*s);}
else x.drawImage(img,0,0,w,h);return c;}
function ctl(html){$('#controls').innerHTML=html;}
function needFile(){if(!files.length)throw new Error('Choose a file first.');return files[0];}

function initTool(kind){
  const drop=$('#drop'),input=$('#file');
  const textKinds=['title-case','hashtag','qr','price','invoice','json','csv-json','base64','hash','uuid','regex','url'];
  if(textKinds.includes(kind)) drop.style.display='none';
  drop.onclick=()=>input.click();
  input.onchange=()=>{files=[...input.files];out('<p class="ok">'+files.length+' file(s) ready: '+files.map(f=>f.name).join(', ')+'</p>');};
  ['dragover','dragleave','drop'].forEach(ev=>drop.addEventListener(ev,e=>{e.preventDefault();drop.classList.toggle('over',ev==='dragover');
    if(ev==='drop'){files=[...e.dataTransfer.files];out('<p class="ok">'+files.length+' file(s) ready.</p>');}}));
  const run=(label,fn)=>{const b=document.createElement('button');b.className='btn';b.textContent=label;
    b.onclick=async()=>{try{out('<p>Working…</p>');await fn();}catch(e){err(e);}};$('#controls').appendChild(b);};
  const field=(id,label,type='text',val='')=>`<label>${label}<input id="${id}" type="${type}" value="${val}"></label>`;
  const area=(id,label,ph='')=>`<label style="flex:1 1 100%">${label}<textarea id="${id}" placeholder="${ph}"></textarea></label>`;

  if(kind==='pdf-merge'){run('Merge PDFs',async()=>{if(files.length<2)throw new Error('Choose at least 2 PDFs.');
    const {PDFDocument}=await pdfLib();const doc=await PDFDocument.create();
    for(const f of files){const src=await PDFDocument.load(await f.arrayBuffer());
      (await doc.copyPages(src,src.getPageIndices())).forEach(p=>doc.addPage(p));}
    dl(new Blob([await doc.save()],{type:'application/pdf'}),'merged.pdf');});}
  if(kind==='pdf-split'){ctl(field('range','Pages (blank = all, e.g. 1-3)'));
    run('Split PDF',async()=>{const f=needFile();const {PDFDocument}=await pdfLib();
      const src=await PDFDocument.load(await f.arrayBuffer());const n=src.getPageCount();
      const r=$('#range').value.trim();let pages;
      if(r){const[a,b]=r.split('-').map(Number);pages=[];for(let i=a;i<=(b||a);i++)if(i>=1&&i<=n)pages.push(i-1);}
      else pages=src.getPageIndices();
      if(pages.length===1){const d=await PDFDocument.create();const[p]=await d.copyPages(src,pages);d.addPage(p);
        dl(new Blob([await d.save()],{type:'application/pdf'}),'page-'+(pages[0]+1)+'.pdf');return;}
      const JSZip=await zipLib();const zip=new JSZip();
      for(const i of pages){const d=await PDFDocument.create();const[p]=await d.copyPages(src,[i]);d.addPage(p);
        zip.file('page-'+(i+1)+'.pdf',await d.save());}
      dl(await zip.generateAsync({type:'blob'}),'split-pages.zip');});}
  if(kind==='pdf-compress'){run('Compress PDF',async()=>{const f=needFile();const {PDFDocument}=await pdfLib();
    const doc=await PDFDocument.load(await f.arrayBuffer());
    const bytes=await doc.save({useObjectStreams:true});
    dl(new Blob([bytes],{type:'application/pdf'}),'compressed.pdf');
    $('#out').insertAdjacentHTML('beforeend',`<p>Before ${(f.size/1024).toFixed(0)} KB → after ${(bytes.length/1024).toFixed(0)} KB. Image-heavy PDFs shrink less with this safe method.</p>`);});}
  if(kind==='pdf-to-image'){const jpg=location.pathname.includes('jpg');
    ctl(field('scale','Scale (2 = high quality)','number','2'));
    run('Convert pages',async()=>{const f=needFile();const lib=await pdfJs();
      const pdf=await lib.getDocument({data:await f.arrayBuffer()}).promise;
      const JSZip=await zipLib();const zip=new JSZip();const scale=+$('#scale').value||2;
      for(let i=1;i<=pdf.numPages;i++){const page=await pdf.getPage(i);const vp=page.getViewport({scale});
        const c=document.createElement('canvas');c.width=vp.width;c.height=vp.height;
        await page.render({canvasContext:c.getContext('2d'),viewport:vp}).promise;
        zip.file('page-'+i+(jpg?'.jpg':'.png'),await canvasBlob(c,jpg?'image/jpeg':'image/png',.92));}
      if(pdf.numPages===1){const page=await pdf.getPage(1);const vp=page.getViewport({scale});
        const c=document.createElement('canvas');c.width=vp.width;c.height=vp.height;
        await page.render({canvasContext:c.getContext('2d'),viewport:vp}).promise;
        dl(await canvasBlob(c,jpg?'image/jpeg':'image/png',.92),'page-1'+(jpg?'.jpg':'.png'));return;}
      dl(await zip.generateAsync({type:'blob'}),'pdf-pages.zip');});}
  if(kind==='images-to-pdf'){run('Make PDF',async()=>{if(!files.length)throw new Error('Choose images first.');
    const {PDFDocument}=await pdfLib();const doc=await PDFDocument.create();
    for(const f of files){const img=await imgFromFile(f);const c=await drawImage(f,img.width,img.height);
      const png=await canvasBlob(c,'image/png');const emb=await doc.embedPng(await png.arrayBuffer());
      const page=doc.addPage([img.width,img.height]);page.drawImage(emb,{x:0,y:0,width:img.width,height:img.height});}
    dl(new Blob([await doc.save()],{type:'application/pdf'}),'images.pdf');});}
  if(kind==='pdf-rotate'){ctl(`<label>Rotate<select id="deg"><option>90</option><option>180</option><option>270</option></select></label>`);
    run('Rotate PDF',async()=>{const f=needFile();const {PDFDocument,degrees}=await pdfLib();
      const doc=await PDFDocument.load(await f.arrayBuffer());
      doc.getPages().forEach(p=>p.setRotation(degrees((p.getRotation().angle+ +$('#deg').value)%360)));
      dl(new Blob([await doc.save()],{type:'application/pdf'}),'rotated.pdf');});}
  if(kind==='pdf-watermark'){ctl(field('wm','Watermark text','text','DrVelu'));
    run('Add watermark',async()=>{const f=needFile();const {PDFDocument,StandardFonts,rgb,degrees}=await pdfLib();
      const doc=await PDFDocument.load(await f.arrayBuffer());
      const font=await doc.embedFont(StandardFonts.HelveticaBold);
      doc.getPages().forEach(p=>{const{w,h}={w:p.getWidth(),h:p.getHeight()};
        p.drawText($('#wm').value,{x:w/2-120,y:h/2,size:54,font,color:rgb(.85,.22,.16),opacity:.28,rotate:degrees(35)});});
      dl(new Blob([await doc.save()],{type:'application/pdf'}),'watermarked.pdf');});}

  if(kind==='image-convert'){ctl(`<label>Format<select id="fmt"><option value="image/png">PNG</option><option value="image/jpeg">JPG</option><option value="image/webp">WebP</option></select></label>`);
    run('Convert image',async()=>{const f=needFile();const img=await imgFromFile(f);
      const c=await drawImage(f,img.width,img.height);const fmt=$('#fmt').value;
      dl(await canvasBlob(c,fmt,.92),'converted.'+fmt.split('/')[1].replace('jpeg','jpg'));});}
  if(kind==='image-compress'){ctl(field('q','Quality 10-100','number','75'));
    run('Compress image',async()=>{const f=needFile();const img=await imgFromFile(f);
      const c=await drawImage(f,img.width,img.height);
      const blob=await canvasBlob(c,'image/jpeg',Math.min(1,Math.max(.1,$('#q').value/100)));
      dl(blob,'compressed.jpg');
      $('#out').insertAdjacentHTML('beforeend',`<p>Before ${(f.size/1024).toFixed(0)} KB → after ${(blob.size/1024).toFixed(0)} KB</p>`);});}
  if(kind==='image-resize'){ctl(field('w','Width px','number','1080')+field('h','Height px (0 = auto)','number','0'));
    run('Resize image',async()=>{const f=needFile();const img=await imgFromFile(f);
      const w=+$('#w').value||img.width;const h=+$('#h').value||Math.round(img.height*w/img.width);
      dl(await canvasBlob(await drawImage(f,w,h),'image/png'),'resized.png');});}
  if(kind==='image-crop'){ctl(`<label>Ratio<select id="ratio"><option value="1">1:1 Square</option><option value="1.777">16:9</option><option value="0.5625">9:16</option><option value="1.91">1.91:1 Link</option></select></label>`);
    run('Crop center',async()=>{const f=needFile();const img=await imgFromFile(f);const r=+$('#ratio').value;
      let w=img.width,h=w/r;if(h>img.height){h=img.height;w=h*r;}
      dl(await canvasBlob(await drawImage(f,Math.round(w),Math.round(h),'cover'),'image/png'),'cropped.png');});}
  if(kind==='favicon'){run('Make favicons ZIP',async()=>{const f=needFile();const JSZip=await zipLib();const zip=new JSZip();
    for(const n of[16,32,64,180,512])zip.file('favicon-'+n+'.png',await canvasBlob(await drawImage(f,n,n,'cover'),'image/png'));
    dl(await zip.generateAsync({type:'blob'}),'favicons.zip');});}
  if(kind==='image-base64'){run('Convert to Base64',async()=>{const f=needFile();
    const r=new FileReader();r.onload=()=>out('<textarea>'+r.result+'</textarea>');r.readAsDataURL(f);});}
  if(kind==='thumbnail'){ctl(`<label>Size<select id="size"><option value="1280x720">YouTube 1280x720</option><option value="1080x1080">Square 1080</option><option value="1080x1920">Shorts 1080x1920</option></select></label>`);
    run('Resize thumbnail',async()=>{const f=needFile();const[w,h]=$('#size').value.split('x').map(Number);
      dl(await canvasBlob(await drawImage(f,w,h,'cover'),'image/jpeg',.92),'thumbnail.jpg');});}
  if(kind==='square'){run('Make square 1080',async()=>{const f=needFile();
    dl(await canvasBlob(await drawImage(f,1080,1080,'contain'),'image/jpeg',.92),'square-product.jpg');});}
  if(kind==='webp-pack'){run('Convert all to WebP ZIP',async()=>{if(!files.length)throw new Error('Choose images first.');
    const JSZip=await zipLib();const zip=new JSZip();
    for(const f of files){const img=await imgFromFile(f);
      zip.file(f.name.replace(/\.[^.]+$/,'')+'.webp',await canvasBlob(await drawImage(f,img.width,img.height),'image/webp',.85));}
    dl(await zip.generateAsync({type:'blob'}),'webp-pack.zip');});}

  // Text / seller / dev tools
  const show=t=>out('<pre>'+t.replace(/&/g,'&amp;').replace(/</g,'&lt;')+'</pre>');
  if(kind==='title-case'){ctl(area('txt','Your text'));
    run('Convert',async()=>{const t=$('#txt').value;show(
      'Title: '+t.toLowerCase().replace(/\b\w/g,c=>c.toUpperCase())+'\nSentence: '+t.charAt(0).toUpperCase()+t.slice(1).toLowerCase()+
      '\nUPPER: '+t.toUpperCase()+'\nlower: '+t.toLowerCase());});}
  if(kind==='hashtag'){ctl(area('txt','Keywords, separated by commas or lines'));
    run('Make hashtags',async()=>{const tags=$('#txt').value.split(/[,\n]/).map(s=>s.trim()).filter(Boolean)
      .map(s=>'#'+s.replace(/[^a-zA-Z0-9 ]/g,'').split(' ').map((w,i)=>i?w.charAt(0).toUpperCase()+w.slice(1):w).join(''));
      show(tags.join(' '));});}
  if(kind==='qr'){ctl(field('txt','Link or text','text','https://tools.drvelu.com'));
    run('Make QR code',async()=>{if(!window.QRCode)await loadScript('https://cdn.jsdelivr.net/npm/qrcode@1.5.3/build/qrcode.min.js');
      const c=document.createElement('canvas');await QRCode.toCanvas(c,$('#txt').value,{width:512,margin:2});
      out('');$('#out').appendChild(c);const b=await canvasBlob(c,'image/png');
      const a=document.createElement('a');a.href=URL.createObjectURL(b);a.download='qr-code.png';a.className='btn';a.textContent='Download QR PNG';
      $('#out').appendChild(document.createElement('br'));$('#out').appendChild(a);});}
  if(kind==='csv-clean'){run('Clean CSV',async()=>{const f=needFile();const text=await f.text();
    let rows=text.split(/\r?\n/).map(r=>r.split(',').map(c=>c.trim()).join(',')).filter(r=>r.replace(/,/g,''));
    rows=[rows[0],...new Set(rows.slice(1))];
    dl(new Blob([rows.join('\n')],{type:'text/csv'}),'cleaned.csv');});}
  if(kind==='price'){ctl(field('cost','Product cost','number','100')+field('ship','Shipping','number','20')+
      field('fee','Platform fee %','number','10')+field('margin','Profit margin %','number','30'));
    run('Calculate price',async()=>{const cost=+$('#cost').value+ +$('#ship').value;
      const price=cost/(1-$('#fee').value/100-$('#margin').value/100);
      show('Selling price: '+price.toFixed(2)+'\nFee: '+(price*$('#fee').value/100).toFixed(2)+
        '\nProfit: '+(price*$('#margin').value/100).toFixed(2));});}
  if(kind==='invoice'){ctl(field('from','From','text','DrVelu')+field('to','Bill to')+field('item','Item')+
      field('amount','Amount','number','100'));
    run('Create invoice',async()=>{const w=window.open('','_blank');
      w.document.write(`<title>Invoice</title><body style="font-family:sans-serif;padding:40px">
      <h1>Invoice</h1><p>From: ${$('#from').value}<br>Bill to: ${$('#to').value}<br>Date: ${new Date().toLocaleDateString()}</p>
      <hr><p>${$('#item').value}</p><h2>Total: ${$('#amount').value}</h2>
      <p>Support: support@drvelu.com</p><script>print()<\/script></body>`);w.document.close();
      out('<p class="ok">Invoice opened. Print or save as PDF.</p>');});}
  if(kind==='json'){ctl(area('txt','JSON'));
    run('Format',async()=>show(JSON.stringify(JSON.parse($('#txt').value),null,2)));
    run('Minify',async()=>show(JSON.stringify(JSON.parse($('#txt').value))));}
  if(kind==='csv-json'){ctl(area('txt','CSV with header row'));
    run('Convert',async()=>{const lines=$('#txt').value.trim().split(/\r?\n/);
      const head=lines[0].split(',').map(s=>s.trim());
      const rows=lines.slice(1).map(l=>Object.fromEntries(l.split(',').map((v,i)=>[head[i],v.trim()])));
      show(JSON.stringify(rows,null,2));});}
  if(kind==='base64'){ctl(area('txt','Text'));
    run('Encode',async()=>show(btoa(unescape(encodeURIComponent($('#txt').value)))));
    run('Decode',async()=>show(decodeURIComponent(escape(atob($('#txt').value.trim())))));}
  if(kind==='hash'){ctl(area('txt','Text'));
    run('Hash',async()=>{const data=new TextEncoder().encode($('#txt').value);let s='';
      for(const a of['SHA-1','SHA-256','SHA-384','SHA-512']){
        const h=await crypto.subtle.digest(a,data);
        s+=a+': '+[...new Uint8Array(h)].map(b=>b.toString(16).padStart(2,'0')).join('')+'\n';}
      show(s);});}
  if(kind==='uuid'){ctl(field('n','How many','number','10'));
    run('Generate UUIDs',async()=>show(Array.from({length:Math.min(1000,+$('#n').value||10)},
      ()=>crypto.randomUUID()).join('\n')));}
  if(kind==='regex'){ctl(field('pat','Pattern','text','\\d+')+area('txt','Test text'));
    run('Test regex',async()=>{const re=new RegExp($('#pat').value,'g');
      const m=[...$('#txt').value.matchAll(re)];
      show(m.length+' match(es)\n'+m.map(x=>x[0]).join('\n'));});}
  if(kind==='url'){ctl(area('txt','URL or text'));
    run('Encode',async()=>show(encodeURIComponent($('#txt').value)));
    run('Decode',async()=>show(decodeURIComponent($('#txt').value.trim())));}
}
