  // ---- Simple SOHO File Storage Frontend (no backend) ----
  // Data model stored in memory with light localStorage persistence for stars, view, and recent activity.

const state = {
    root: 'my-drive',      // my-drive | starred | trash
    view: localStorage.getItem('view') || 'grid', // grid | list
    sort: localStorage.getItem('sort') || 'name',
    path: [],              // array of folder IDs from root
    search: '',
    selected: null,        // {type:'file'|'folder', id}
    stars: JSON.parse(localStorage.getItem('stars')||'[]'),
    trash: JSON.parse(localStorage.getItem('trash')||'[]'),
    activity: JSON.parse(localStorage.getItem('activity')||'[]'),
  };

  // Utility helpers
  const $ = (q, el=document) => el.querySelector(q);
  const $$ = (q, el=document) => Array.from(el.querySelectorAll(q));
  const fmtSize = bytes => {
    if (bytes === 0 || bytes == null) return '—';
    const units = ['B','KB','MB','GB','TB'];
    const i = Math.floor(Math.log(bytes)/Math.log(1024));
    return (bytes/Math.pow(1024,i)).toFixed(i?1:0) + ' ' + units[i];
  };
  const fmtDate = iso => new Date(iso).toLocaleString();
  const isStarred = id => state.stars.includes(id);
  const inTrash = id => state.trash.includes(id);
  const save = () => {
    localStorage.setItem('view', state.view);
    localStorage.setItem('sort', state.sort);
    localStorage.setItem('stars', JSON.stringify(state.stars));
    localStorage.setItem('trash', JSON.stringify(state.trash));
    localStorage.setItem('activity', JSON.stringify(state.activity.slice(-30)));
  };

  // Navigation helpers
  function currentFolderId() {
    if (state.root === 'my-drive') return state.path[state.path.length-1] || 'root';
    if (state.root === 'starred') return null; // special view
    if (state.root === 'trash') return null;   // special view
  }

  function buildBreadcrumbs() {
    const crumbs = [];
    if (state.root === 'my-drive') {
      crumbs.push({ id:'root', name:'My Drive' });
      let id = 'root';
      for (const fid of state.path) {
        id = fid;
        crumbs.push({ id, name: db.folders[id].name });
      }
    } else if (state.root === 'starred') {
      crumbs.push({ id:null, name:'Starred' });
    } else if (state.root === 'trash') {
      crumbs.push({ id:null, name:'Trash' });
    }
    return crumbs;
  }

  function listItems() {
    let folders = [];
    let files = [];

    if (state.root === 'starred') {
      // All starred items not trashed
      const starredFolderIds = Object.values(db.folders).map(f=>f.id).filter(id=>isStarred(id) && !inTrash(id));
      const starredFileIds = Object.values(db.files).map(f=>f.id).filter(id=>isStarred(id) && !inTrash(id));
      folders = starredFolderIds.map(id=>db.folders[id]);
      files = starredFileIds.map(id=>db.files[id]);
    } else if (state.root === 'trash') {
      const trashedFolderIds = Object.values(db.folders).map(f=>f.id).filter(inTrash);
      const trashedFileIds = Object.values(db.files).map(f=>f.id).filter(inTrash);
      folders = trashedFolderIds.map(id=>db.folders[id]);
      files = trashedFileIds.map(id=>db.files[id]);
    } else {
      const fid = currentFolderId();
      folders = Object.values(db.folders).filter(f=>f.parent===fid && !inTrash(f.id));
      files = Object.values(db.files).filter(f=>f.folder===fid && !inTrash(f.id));
    }

    // Search filter
    const q = state.search.trim().toLowerCase();
    if (q) {
      const match = it => it.name.toLowerCase().includes(q) || (it.owner||'').toLowerCase().includes(q);
      folders = folders.filter(match);
      files = files.filter(match);
      $('#filterBadge').style.display = 'inline-block';
    } else {
      $('#filterBadge').style.display = 'none';
    }

    // Sorting
    const cmp = {
      name: (a,b)=> a.name.localeCompare(b.name),
      modified: (a,b)=> new Date(b.modified||0) - new Date(a.modified||0),
      size: (a,b)=> (b.size||0) - (a.size||0),
      type: (a,b)=> (a.ext||'folder').localeCompare(b.ext||'folder')
    }[state.sort];

    folders.sort(cmp);
    files.sort(cmp);

    return { folders, files };
  }

  // Rendering
  function renderBreadcrumbs() {
    const bc = $('#breadcrumbs');
    bc.innerHTML = '';
    for (let i=0;i<buildBreadcrumbs().length;i++) {
      const c = buildBreadcrumbs()[i];
      if (i>0) bc.insertAdjacentHTML('beforeend', '<span style="color:var(--muted)">/</span>');
      if (c.id) {
        const a = document.createElement('a');
        a.href = '#'; a.textContent = c.name; a.dataset.id = c.id;
        a.onclick = (e)=>{ e.preventDefault(); if (c.id==='root'){ state.path=[]; } else {
          const idx = state.path.indexOf(c.id);
          state.path = state.path.slice(0, idx+1);
        } renderAll(); };
        bc.appendChild(a);
      } else {
        const span = document.createElement('span'); span.textContent = c.name; bc.appendChild(span);
      }
    }
  }

  function iconFor(extOrFolder) {
    const div = document.createElement('div');
    div.className = 'filetype ' + (
      extOrFolder==='folder' ? 'ft-folder' :
      extOrFolder==='doc' ? 'ft-doc' :
      extOrFolder==='sheet' ? 'ft-sheet' :
      extOrFolder==='slide' ? 'ft-slide' :
      extOrFolder==='pdf' ? 'ft-pdf' :
      extOrFolder==='img' ? 'ft-img' : 'ft-zip'
    );
    div.textContent = (extOrFolder==='folder' ? 'F' : extOrFolder.toUpperCase().slice(0,2));
    return div;
  }

  function openFolder(id) {
    if (state.root==='starred' || state.root==='trash') return;
    state.path.push(id);
    renderAll();
  }

  function selectItem(item) {
    state.selected = item; renderDetails();
  }

  function renderGrid(items) {
    const root = $('#content');
    root.className = 'grid';
    root.innerHTML = '';

    const mkCard = (title, subtitle, icon, onOpen, id, starred) => {
      const card = document.createElement('div'); card.className = 'card'; card.tabIndex = 0;
      const head = document.createElement('div'); head.style.display = 'flex'; head.style.justifyContent = 'space-between';
      const name = document.createElement('div'); name.className = 'name'; name.style.fontWeight = '600'; name.appendChild(icon);
      const nameText = document.createElement('span'); nameText.textContent = title; name.appendChild(nameText);
      const star = document.createElement('span'); star.className = 'star'; star.textContent = starred ? '⭐' : '☆'; star.title = 'Toggle star'; star.onclick = (e)=>{ e.stopPropagation(); toggleStar(id); };
      head.appendChild(name); head.appendChild(star);
      const sub = document.createElement('div'); sub.style.color = 'var(--muted)'; sub.style.fontSize = '12px'; sub.textContent = subtitle;
      card.appendChild(head); card.appendChild(sub);
      card.oncontextmenu = (e)=>openContext(e, id);
      card.onclick = ()=> onOpen();
      card.onfocus = ()=> selectItem(null);
      root.appendChild(card);
      return card;
    }

    for (const f of items.folders) {
      const subtitle = (db.folders[f.id].children.length + Object.values(db.files).filter(x=>x.folder===f.id).length) + ' items';
      const el = mkCard(f.name, subtitle, iconFor('folder'), ()=>openFolder(f.id), f.id, isStarred(f.id));
      el.onmousemove = ()=> selectItem({type:'folder', id:f.id});
    }

    for (const f of items.files) {
      const subtitle = `${f.owner} • ${fmtDate(f.modified)} • ${fmtSize(f.size)}`;
      const el = mkCard(f.name, subtitle, iconFor(f.ext), ()=> selectItem({type:'file', id:f.id}), f.id, isStarred(f.id));
      el.onmousemove = ()=> selectItem({type:'file', id:f.id});
    }
  }

  function renderList(items) {
    const root = $('#content');
    root.className = '';
    root.innerHTML = '';
    $('#listHeader').style.display = 'grid';

    const mkRow = (cols, id, starred, onOpen) => {
      const row = document.createElement('div'); row.className = 'row'; row.tabIndex = 0; row.oncontextmenu = (e)=>openContext(e, id);
      cols.forEach(c=>{ const d=document.createElement('div'); d.appendChild(c); row.appendChild(d); });
      row.onclick = onOpen; root.appendChild(row); return row;
    }

    for (const f of items.folders) {
      const name = document.createElement('div'); name.className='name'; name.appendChild(iconFor('folder'));
      const text = document.createElement('span'); text.textContent = f.name; name.appendChild(text);
      const star = document.createElement('span'); star.className='star'; star.textContent = isStarred(f.id)?'⭐':'☆'; star.onclick=(e)=>{e.stopPropagation(); toggleStar(f.id);} ; name.appendChild(star);
      const row = mkRow([name, document.createTextNode(f.owner||'—'), document.createTextNode('—'), document.createTextNode('—')], f.id, isStarred(f.id), ()=>openFolder(f.id));
      row.onmousemove = ()=> selectItem({type:'folder', id:f.id});
    }

    for (const f of items.files) {
      const name = document.createElement('div'); name.className='name'; name.appendChild(iconFor(f.ext));
      const text = document.createElement('span'); text.textContent = f.name; name.appendChild(text);
      const star = document.createElement('span'); star.className='star'; star.textContent = isStarred(f.id)?'⭐':'☆'; star.onclick=(e)=>{e.stopPropagation(); toggleStar(f.id);} ; name.appendChild(star);
      const row = mkRow([name, document.createTextNode(f.owner||'—'), document.createTextNode(fmtDate(f.modified)), document.createTextNode(fmtSize(f.size))], f.id, isStarred(f.id), ()=> selectItem({type:'file', id:f.id}));
      row.onmousemove = ()=> selectItem({type:'file', id:f.id});
    }
  }

  function renderDetails() {
    const sel = state.selected;
    const icon = $('#detailsHeader .filetype');
    const name = $('#detailsName');
    const path = $('#detailsPath');
    const meta = $('#meta');
    const activity = $('#activity');

    if (!sel) {
      icon.className = 'filetype ft-folder'; icon.textContent = 'F';
      name.textContent = buildBreadcrumbs().slice(-1)[0]?.name || '—';
      path.textContent = (buildBreadcrumbs().map(c=>c.name).join(' / '));
      meta.innerHTML = '<div>Type</div><div>Folder</div><div>Owner</div><div>—</div><div>Modified</div><div>—</div><div>Size</div><div>—</div><div>Tags</div><div>—</div>';
      activity.textContent = 'No recent activity.';
      return;
    }

    if (sel.type==='folder') {
      const f = db.folders[sel.id];
      icon.className = 'filetype ft-folder'; icon.textContent = 'F';
      name.textContent = f.name; path.textContent = buildPath(f.id);
      meta.innerHTML = `
        <div>Type</div><div>Folder</div>
        <div>Owner</div><div>${f.owner||'—'}</div>
        <div>Modified</div><div>—</div>
        <div>Size</div><div>—</div>
        <div>Tags</div><div>${isStarred(f.id)?'⭐ Starred':'—'}</div>`;
      activity.textContent = recentActivityFor(sel.id) || 'No recent activity.';
    } else {
      const f = db.files[sel.id];
      icon.className = 'filetype ' + ( 'ft-' + f.ext ); icon.textContent = f.ext.toUpperCase().slice(0,2);
      name.textContent = f.name; path.textContent = buildPath(f.folder) + ' / ' + f.name;
      meta.innerHTML = `
        <div>Type</div><div>${f.ext.toUpperCase()}</div>
        <div>Owner</div><div>${f.owner||'—'}</div>
        <div>Modified</div><div>${fmtDate(f.modified)}</div>
        <div>Size</div><div>${fmtSize(f.size)}</div>
        <div>Tags</div><div>${isStarred(f.id)?'⭐ Starred':'—'}</div>`;
      activity.textContent = recentActivityFor(sel.id) || 'No recent activity.';
    }
  }

  function renderFolderTree() {
    const tree = $('#folderTree');
    tree.innerHTML = '';

    function renderNode(fid, depth=0) {
      const f = db.folders[fid];
      const row = document.createElement('div'); row.className='tree-item';
      const tw = document.createElement('div'); tw.className='twist'; tw.textContent = f.children.length? '›':'·';
      const name = document.createElement('div'); name.textContent = f.name; name.style.paddingLeft = (depth*8)+'px';
      const badge = document.createElement('div'); badge.className='badge'; badge.textContent = f.shared? 'Shared':'Private';
      row.appendChild(tw); row.appendChild(name); row.appendChild(badge);
      row.onclick = ()=>{ state.root='my-drive'; const idx = f.id==='root'? -1 : state.path.indexOf(f.id); state.path = (idx>=0? state.path.slice(0, idx+1) : findPath('root', f.id)); renderAll(); };
      tree.appendChild(row);
      for (const child of f.children) renderNode(child, depth+1);
    }

    renderNode('root');
  }

  function renderAll() {
    // Update active nav
    $$('.nav-item').forEach(n=>n.classList.toggle('active', n.dataset.root===state.root));

    // Breadcrumbs
    renderBreadcrumbs();

    // Items
    const items = listItems();
    $('#resultCount').textContent = `${items.folders.length + items.files.length} items`;

    $('#listHeader').style.display = state.view==='list' ? 'grid' : 'none';
    $('#toggleView').textContent = state.view==='list' ? '🔳 Grid' : '📄 List';

    if (state.view==='grid') renderGrid(items); else renderList(items);

    // Folder tree
    renderFolderTree();

    // Details
    renderDetails();
  }

  // Context menu & actions
  function openContext(e, id) {
    e.preventDefault();
    const menu = $('#ctx');
    menu.style.display = 'block';
    menu.style.left = e.clientX + 'px';
    menu.style.top = e.clientY + 'px';
    menu.dataset.id = id;
  }
  function closeContext() { const menu=$('#ctx'); menu.style.display='none'; menu.dataset.id=''; }

  function toggleStar(id) {
    const set = new Set(state.stars);
    set.has(id) ? set.delete(id) : set.add(id);
    state.stars = Array.from(set); save(); renderAll();
    logActivity(id, (isStarred(id)?'Starred':'Unstarred'));
  }

  function moveToTrash(id) {
    if (!state.trash.includes(id)) state.trash.push(id);
    save(); renderAll(); logActivity(id,'Moved to Trash');
  }

  function rename(id) {
    openModal('Rename', 'Rename to…', 'Rename', async (value)=>{
      if (!value.trim()) return;
      if (db.files[id]) db.files[id].name = value.trim();
      if (db.folders[id]) db.folders[id].name = value.trim();
      renderAll(); logActivity(id,'Renamed');
    }, (db.files[id]?.name || db.folders[id]?.name || 'Untitled'));
  }

  function download(id) {
    const name = db.files[id]?.name || '';
    if (!name) return;
    const url = id2url('download',id);
    download_url(url,name);
    logActivity(id,'Downloaded');
  }

  function check_root_state_warning(action) {
    if (state.root === 'my-drive') return false;
    // special view
    openModalMsg(action, 'Action '+action+' is not suppored in '+state.root, (value)=>{});
    return true;
  }

  function id2url(backend, id) {
    // id = prefix "root::" + path
    // substitute backslashes with forward slashes for windows compatibility
    return '/backend/'+ backend +'/' + id.replace(/^.*::/, '').replace(/\\/g, '/');
  }

  function name2id(parent, name) {
    if (parent == "root" || parent == "sharedroot") return parent + '::' + name;
    return parent + '/' + name;
  }

  function newFolder() {
    if (check_root_state_warning('New Folder')) {
	return;
    }
    openModal('New Folder', 'Folder name', 'Create', (value)=>{
    const name = value.trim() || 'Untitled Folder';
    const parent = currentFolderId();
    const id = name2id(parent, name);
    const url = id2url('mkdir',id);
    //navigator.sendBeacon(url);
    const res = fetch(url, { credentials: 'include' })
      .then(response => response.text())
      .then(data => {
	  console.log('Response:', data);
	  db.folders[id] = { id, name, parent, children:[], owner:'me', shared:false };
	  db.folders[parent].children.push(id);
	  renderAll(); logActivity(id,'Created folder');
      })
      .catch(error => {
	  console.error('Error:', error);
	  logActivity(id,'Failed to create folder');
      });
    });
  }

  function name2ext(name) {
    const ext = (name.split('.').pop() || '').toLowerCase();
    const extMap = { md:'doc', txt:'doc', doc:'doc', docx:'doc', xls:'sheet', xlsx:'sheet', csv:'sheet', ppt:'slide', pptx:'slide', pdf:'pdf', png:'img', jpg:'img', jpeg:'img', gif:'img', zip:'zip' };
    const type = extMap[ext] || 'doc';
  }
  function upload() {
    const folder = currentFolderId();
    const dest = buildPath(folder || 'root') || 'My Drive';
    const destdir = (folder == 'root')? '':folder;
    openModalUpload('Upload to '+dest, 'File to upload', destdir, (value)=>{
      const rawname = value.trim() || 'Uploaded.txt';
      const name = rawname.replace(/^C:.fakepath./,'');
      const id = destdir+'/'+name;
      const ext = name2ext(name);
      db.files[id] = { id, name, ext, size: Math.floor(Math.random()*1_000_000)+1_000, folder, owner:'me', modified: new Date().toISOString() };
      renderAll(); logActivity(id,'Uploaded');
    });
  }

  function openModal(title, label, okText, onOk, preset='') {
    $('#modalTitle').textContent = title;
    $('#modalBody label').textContent = label;
    $('#modalOK').textContent = okText;
    $('#modalBackdrop').style.display = 'flex';
    const input = $('#modalInput'); input.value = preset; input.focus(); input.select();
    const ok = ()=>{ onOk && onOk(input.value); closeModal(); };
    const cancel = ()=> closeModal();
    $('#modalOK').onclick = ok; $('#modalCancel').onclick = cancel;
    function onKey(e){ if(e.key==='Enter'){ok();} if(e.key==='Escape'){cancel();} }
    input.onkeydown = onKey; document.onkeydown = onKey;
  }
  function closeModal(){ $('#modalBackdrop').style.display = 'none'; document.onkeydown = null; }

  function openModalMsg(title, label, preset='') {
    $('#modalTitleMsg').textContent = title;
    $('#modalBodyMsg label').textContent = label;
    $('#modalBackdropMsg').style.display = 'flex';
    const ok = ()=>{ closeModalMsg(); };
    const cancel = ()=> closeModalMsg();
    $('#modalOKMsg').onclick = ok; $('#modalCancelMsg').onclick = cancel;
    function onKey(e){ if(e.key==='Enter'){ok();} if(e.key==='Escape'){cancel();} }
    input.onkeydown = onKey; document.onkeydown = onKey;
  }
  function closeModalMsg(){ $('#modalBackdropMsg').style.display = 'none'; document.onkeydown = null; }

  function openModalUpload(title, label, destdir, onOk) { // , okText
    $('#modalTitleUpload').textContent = title;
    $('#modalBodyUploadFile label').textContent = label;
    //$('#modalOKUpload').textContent = okText;
    $('#modalBackdropUpload').style.display = 'flex';
    const dir = $('#modalInputUploadDir'); dir.value = destdir;
    const input = $('#modalInputUploadFile');
    const ok = ()=>{ onOk && onOk(input.value); closeModalUpload(); };
    const cancel = ()=> closeModalUpload();
    $('#modalOKUpload').onclick = ok; $('#modalCancelUpload').onclick = cancel;
    function onKey(e){ if(e.key==='Enter'){ok();} if(e.key==='Escape'){cancel();} }
    input.onkeydown = onKey; document.onkeydown = onKey;
  }
  function closeModalUpload(){ $('#modalBackdropUpload').style.display = 'none'; document.onkeydown = null; }

  function buildPath(fid) {
    const names = [];
    let id = fid;
    while (id) { const f = db.folders[id]; if (!f) break; names.push(f.name); id = f.parent; }
    return names.reverse().join(' / ');
  }

  function findPath(fromId, toId) {
    // naive DFS for demo
    const path = [];
    function walk(id) {
      if (id===toId) return true;
      const f = db.folders[id];
      for (const c of f.children) { path.push(c); if (walk(c)) return true; path.pop(); }
      return false;
    }
    walk(fromId);
    return path;
  }

  function logActivity(id, action) {
    state.activity.push({ id, action, at: new Date().toISOString() }); save(); renderDetails();
  }
  function recentActivityFor(id) {
    const a = state.activity.filter(x=>x.id===id).slice(-5).reverse();
    return a.map(x=> `${x.action} • ${new Date(x.at).toLocaleString()}`).join('\n');
  }

  // Event bindings
  function bindEvents() {
    $('#toggleView').onclick = ()=>{ state.view = state.view==='grid'?'list':'grid'; save(); renderAll(); };
    $('#sort').value = state.sort; $('#sort').onchange = (e)=>{ state.sort = e.target.value; save(); renderAll(); };
    $('#search').oninput = (e)=>{ state.search = e.target.value; renderAll(); };
    $('#clearSearch').onclick = ()=>{ state.search=''; $('#search').value=''; renderAll(); };
    $('#newBtn').onclick = newFolder; $('#uploadBtn').onclick = upload;

    // Keyboard: Cmd/Ctrl+K to focus search
    document.addEventListener('keydown', (e)=>{ if ((e.metaKey||e.ctrlKey) && e.key.toLowerCase()==='k'){ e.preventDefault(); $('#search').focus(); } });

    // Nav roots
    $$('.nav-item').forEach(n=> n.onclick = ()=>{ state.root = n.dataset.root; state.path = []; renderAll(); });

    // Close context menu on click elsewhere
    document.addEventListener('click', ()=> closeContext());

    // Context menu actions
    $('#ctx').addEventListener('click', (e)=>{
      const id = $('#ctx').dataset.id; if (!id) return; const action = e.target.closest('button')?.dataset.action; if(!action) return;
      if (action==='star') toggleStar(id);
      if (action==='trash') moveToTrash(id);
      if (action==='rename') rename(id);
      if (action==='download') download(id);
      if (action==='open' && db.folders[id]) openFolder(id);
      closeContext();
    });
  }

  // Init
  bindEvents();
  renderAll();
