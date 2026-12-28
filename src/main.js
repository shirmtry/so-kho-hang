const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
let items = store.get('items', []);
let keyword = '';
function render() {
  $('#s-items').textContent = items.length;
  $('#s-qty').textContent = fmt(items.reduce((s, it) => s + (Number(it.qty) || 0), 0));
  $('#s-val').textContent = vnd(items.reduce((s, it) => s + (Number(it.qty) || 0) * (Number(it.cost) || 0), 0));
  const k = keyword.trim().toLowerCase();
  const view = items.filter((it) => it.name.toLowerCase().includes(k));
  if (!view.length) {
    $('#list').innerHTML = '<div class="empty">' + (items.length ? 'Không tìm thấy hàng nào.' : 'Kho đang trống — thêm mặt hàng đầu tiên ở trên nhé!') + '</div>';
    return;
  }
  $('#list').innerHTML = '<div style="overflow-x:auto"><table><thead><tr><th>Hàng</th><th>Số lượng</th><th>Giá nhập</th><th>Giá trị</th><th></th></tr></thead><tbody>' +
    view.map((it) => {
      const low = Number(it.qty) <= Number(it.min);
      return '<tr><td><b>' + esc(it.name) + '</b>' + (low ? ' <span class="pill low">Sắp hết</span>' : '') + '</td>' +
        '<td><button class="btn sm" data-dec="' + it.id + '">−</button> <b class="' + (low ? 'low' : '') + '">' + it.qty + '</b> <button class="btn sm" data-inc="' + it.id + '">+</button></td>' +
        '<td>' + vnd(it.cost) + '</td><td>' + vnd((Number(it.qty) || 0) * (Number(it.cost) || 0)) + '</td>' +
        '<td><button class="btn sm danger" data-del="' + it.id + '">✕</button></td></tr>';
    }).join('') + '</tbody></table></div>';
}
$('#btn-add').addEventListener('click', () => {
  const name = $('#name').value.trim();
  if (!name) { toast('Nhập tên hàng trước đã'); return; }
  items.push({ id: Date.now(), name: name, qty: Math.max(0, Number($('#qty').value) || 0), cost: Math.max(0, Number($('#cost').value) || 0), min: Math.max(0, Number($('#min').value) || 0) });
  store.set('items', items);
  $('#name').value = ''; $('#qty').value = 1; $('#cost').value = 0;
  render(); toast('Đã thêm vào kho');
});
$('#search').addEventListener('input', (e) => { keyword = e.target.value; render(); });
$('#list').addEventListener('click', (e) => {
  const b = e.target.closest('button');
  if (!b) return;
  if (b.dataset.del) { items = items.filter((it) => String(it.id) !== b.dataset.del); toast('Đã xóa mặt hàng'); }
  else if (b.dataset.inc) { const it = items.find((x) => String(x.id) === b.dataset.inc); if (it) it.qty = Number(it.qty) + 1; }
  else if (b.dataset.dec) { const it = items.find((x) => String(x.id) === b.dataset.dec); if (it) it.qty = Math.max(0, Number(it.qty) - 1); }
  store.set('items', items); render();
});
$('#name').addEventListener('keydown', (e) => { if (e.key === 'Enter') $('#btn-add').click(); });
render();
