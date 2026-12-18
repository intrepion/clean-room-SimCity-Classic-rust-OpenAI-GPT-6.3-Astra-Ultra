import { Sandbox } from './generated/ebbstreet_web';

type Point = {x: number; y: number};
type Drag = {pointer: number; from: Point; previous: Point; pan: boolean; left: number; top: number};
const clamp = (n: number, max: number) => Math.max(0, Math.min(n, max));
const node = (id: string) => document.getElementById(id)!;
const tools = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-tool]'));
const hints: Record<string, string> = {
  Road: 'Drag to lay roads. Roads carry power to the lots beside them.',
  Power: 'Place a power station next to a road to supply the whole street network.',
  Homes: 'Zone homes beside a powered street. Residents move in each month.',
  Shops: 'Zone shops near your residents to create jobs.',
  Industry: 'Create jobs. Keep factories away from homes or add parks.',
  Park: 'Place a park beside housing to offset industrial noise.',
  Bridge: 'Drag across water between roads to extend the power network.',
  Clear: 'Remove a structure or zone without a refund. Clearing a bridge restores water.',
  Inspect: 'Select any lot to see its development and what it needs.',
  Pan: 'Drag to move around the map. Use + or − to zoom.',
};

// Pointer, touch and keyboard all issue the same tile commands.
export function bindMap(canvas: HTMLCanvasElement, read: () => Sandbox, refresh: () => void) {
  let drag: Drag | undefined;
  let tool = '';
  let watched: Point | undefined;
  const marker = node('marker');
  const view = {left: 52, top: 57, cols: 24};
  const rows = () => view.cols * 5 / 8;
  const cursor = node('cursor');
  const notice = node('notice');
  const point: Point = {x: 64, y: 64};

  function select(button: HTMLButtonElement) {
    watched = undefined;
    marker.hidden = true;
    tool = button.dataset.tool!;
    for (const other of tools) other.ariaPressed = String(other === button);
    canvas.style.cursor = tool === 'Pan' ? 'grab' : 'crosshair';
    node('selection').textContent = tool;
    const price = tool === 'Pan' || tool === 'Inspect' ? null : Sandbox.cost(tool);
    node('price').textContent = price === null ? '' : price === 0 ? 'Free' : price + ' coins';
    notice.textContent = hints[tool];
  }

  function aim(x: number, y: number) {
    point.x = clamp(x, 127);
    point.y = clamp(y, 127);
    cursor.hidden = tool === 'Pan';
    cursor.style.width = 100 / view.cols + '%';
    cursor.style.left = 100 * (point.x - view.left) / view.cols + '%';
    cursor.style.top = 100 * (point.y - view.top) / rows() + '%';
  }

  function reveal() {
    aim(view.left + Math.floor(view.cols / 2), view.top + Math.floor(rows() / 2));
    watched = {...point};
    inspect();
  }

  function move(left: number, top: number) {
    view.left = clamp(left, 128 - view.cols);
    view.top = clamp(top, 128 - rows());
    cursor.hidden = true;
    if (watched && (watched.x < view.left || watched.x >= view.left + view.cols ||
                    watched.y < view.top || watched.y >= view.top + rows())) {
      watched = undefined;
      marker.hidden = true;
      notice.textContent = hints[tool];
    }
    refresh();
  }

  function zoom(by: number, fx = .5, fy = .5) {
    const size = Math.max(8, Math.min(view.cols + by, 48));
    const delta = view.cols - size;
    view.cols = size;
    (node('in') as HTMLButtonElement).disabled = size === 8;
    (node('out') as HTMLButtonElement).disabled = size === 48;
    move(view.left + Math.round(delta * fx), view.top + Math.round(delta * fy * 5 / 8));
  }

  function inspect() {
    if (!watched) return;
    const {x, y} = watched;
    const reason = x + ', ' + y + ' · ' + read().inspect(x,y);
    if (notice.textContent !== reason) notice.textContent = reason;
    marker.hidden = tool !== 'Inspect';
    marker.style.width = 100 / view.cols + '%';
    marker.style.left = 100 * (x - view.left) / view.cols + '%';
    marker.style.top = 100 * (y - view.top) / rows() + '%';
  }

  function act({x, y}: Point) {
    if (canvas.inert || tool === 'Pan') return;
    const town = read();
    try {
      if (tool !== 'Inspect') town.place(x, y, tool);
      watched = {x,y};
    } catch (error) { watched = undefined; notice.textContent = String(error); }
  }

  function hit(e: PointerEvent) {
    const box = canvas.getBoundingClientRect();
    return {
      x: view.left + clamp(Math.floor((e.clientX-box.left)*view.cols/box.width), view.cols-1),
      y: view.top + clamp(Math.floor((e.clientY-box.top)*rows()/box.height), rows()-1),
    };
  }

  canvas.oncontextmenu = e => e.preventDefault();
  canvas.onpointerdown = e => {
    if (drag || !e.isPrimary) return;
    canvas.setPointerCapture(e.pointerId);
    const tile = hit(e);
    const pan = tool === 'Pan' || e.button !== 0 || e.shiftKey;
    drag = {pointer:e.pointerId, from:{x:e.clientX,y:e.clientY}, previous:tile, pan, left:view.left, top:view.top};
    if (!pan) {
      aim(tile.x,tile.y);
      act(tile);
      refresh();
    }
  };
  canvas.onpointermove = e => {
    if (!e.isPrimary) return;
    if (drag?.pan) {
      const side = canvas.clientWidth / view.cols;
      move(drag.left + Math.round((drag.from.x-e.clientX)/side),drag.top + Math.round((drag.from.y-e.clientY)/side));
      return;
    }
    const tile = hit(e);
    aim(tile.x,tile.y);
    if (!drag || drag.pointer !== e.pointerId) return;
    // Interpolate a connected path even if the pointer skips whole tiles.
    const p = drag.previous;
    if (p.x === tile.x && p.y === tile.y) return;
    while (p.x !== tile.x || p.y !== tile.y) {
      if (Math.abs(tile.x-p.x) >= Math.abs(tile.y-p.y)) p.x += Math.sign(tile.x-p.x);
      else p.y += Math.sign(tile.y-p.y);
      act(p);
    }
    refresh();
  };
  canvas.onlostpointercapture = () => { drag = undefined; };
  canvas.onpointerleave = () => { if (!drag) cursor.hidden = true; };
  canvas.onwheel = e => {
    e.preventDefault();
    if (drag) return;
    const rect = canvas.getBoundingClientRect();
    zoom(Math.sign(e.deltaY)*8,(e.clientX-rect.left)/rect.width,(e.clientY-rect.top)/rect.height);
  };
  node('in').onclick = () => zoom(-8);
  node('out').onclick = () => zoom(8);
  function center() {
    zoom(24-view.cols);
    move(52,57);
    point.x = point.y = 64;
  }
  node('center').onclick = center;
  for (const b of tools) b.onclick = () => select(b);
  select(tools[0]);

  document.addEventListener('keydown', e => {
    if (document.querySelector('dialog[open]') || e.ctrlKey || e.metaKey || e.altKey ||
        e.target instanceof HTMLInputElement || drag) return;
    if (/^[0-9]$/.test(e.key)) {
      select(tools[(Number(e.key)+9)%10]);
      if (cursor.hidden && tool !== 'Pan') reveal();
      canvas.focus({preventScroll: true});
    }
    if (e.key === '+' || e.key === '=') zoom(-8);
    if (e.key === '-') zoom(8);
    if (e.key === 'Escape') select(tools[8]);
    if (e.key === 'Enter' && e.target === canvas) {
      if (cursor.hidden) return reveal();
      act(point);
      refresh();
    }
    if (!['ArrowUp','ArrowDown','ArrowLeft','ArrowRight'].includes(e.key)) return;
    e.preventDefault();
    const dx = Number(e.key==='ArrowRight') - Number(e.key==='ArrowLeft');
    const dy = Number(e.key==='ArrowDown') - Number(e.key==='ArrowUp');
    if (e.shiftKey || tool === 'Pan') return move(view.left+dx,view.top+dy);
    const x = cursor.hidden ? view.left+Math.floor(view.cols/2) : point.x;
    const y = cursor.hidden ? view.top+Math.floor(rows()/2) : point.y;
    move(Math.min(x+dx,Math.max(view.left,x+dx-view.cols+1)),
         Math.min(y+dy,Math.max(view.top,y+dy-rows()+1)));
    aim(x+dx,y+dy);
    canvas.focus({preventScroll:true});
    watched = {...point};
    inspect();
  });
  return {view, inspect, reset() { select(tools[0]); center(); }};
}
