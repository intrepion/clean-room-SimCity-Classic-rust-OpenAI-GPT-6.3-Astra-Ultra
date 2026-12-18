import { bindSaves } from './saves';
import { bindMap } from './map';
import init, { Chart, Sandbox } from './generated/ebbstreet_web';

const el = (id: string) => document.getElementById(id)!;
const number = new Intl.NumberFormat('en-US');
const months = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' ');
const speedButtons = document.querySelectorAll<HTMLButtonElement>('[data-speed]');
const tax = el('tax') as HTMLInputElement;
const motion = matchMedia('(prefers-reduced-motion: reduce)');
const monthTicks = 50;

async function start() {
  await init();
  let town = Sandbox.start();
  const canvas = document.querySelector('canvas')!;
  let chart: Chart | undefined;
  const map = bindMap(canvas, () => town, refresh);
  let running = false;
  let speed = 1;
  let last = 0;
  let remainder = 0;
  let frame = 0;

  function draw() {
    if (!chart) return;
    const scale = Math.min(2,window.devicePixelRatio);
    const w = Math.round(canvas.clientWidth * scale);
    const h = Math.round(canvas.clientHeight * scale);
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    const seconds = motion.matches ? 0 : Number(town.tick() % 36000n) / 10 + remainder / 1000;
    try {
      chart.town(town, map.view.left, map.view.top, map.view.cols, seconds);
      el('loading').hidden = true;
    } catch (error) {
      chart = undefined;
      mapError(error);
    }
  }

  function mapError(error: unknown) {
    console.error(error);
    play(false);
    canvas.inert = true;
    el('loading').hidden = false;
    el('loading').textContent = 'Map unavailable. Check WebGPU or WebGL2 and reload.';
  }

  function refresh() {
    map.inspect();
    el('residents').textContent = number.format(town.population());
    el('treasury').textContent = number.format(town.money());
    el('jobs').textContent = number.format(town.jobs());
    el('balance').textContent = (town.balance() >= 0n ? '+' : '') + number.format(town.balance());
    tax.value = String(town.tax());
    el('rate').textContent = town.tax() + '%';
    const month = Math.floor(Number(town.tick()) / monthTicks);
    el('date').textContent = months[month%12] + ' ' + (1900 + Math.floor(month/12));
    town.demand().forEach((value,i)=>{
      const meter = el('demand-'+i) as HTMLMeterElement;
      meter.value = value;
      meter.title = String(value);
      el('level-'+i).textContent = (value > 0 ? '+' : '') + value;
    });
    draw();
  }

  function animate(now: number) {
    if (!running) return;
    remainder += Math.max(0,now-last) * speed;
    last = now;
    const ticks = Math.floor(remainder / 100);
    remainder -= ticks * 100;
    const month = town.tick() / BigInt(monthTicks);
    if (ticks) town.advance(ticks);
    if (month !== town.tick() / BigInt(monthTicks)) refresh();
    else if (!motion.matches) draw();
    frame = requestAnimationFrame(animate);
  }

  function play(next: boolean) {
    cancelAnimationFrame(frame);
    running = next;
    last = performance.now();
    el('play').setAttribute('aria-label',running ? 'Pause' : 'Play');
    el('play').title = running ? 'Pause' : 'Play';
    el('play').textContent = running ? 'Ⅱ' : '▶';
    if (running) frame = requestAnimationFrame(animate);
  }

  function replace(next: Sandbox) {
    town.free();
    town = next;
    remainder = 0;
    map.reset();
    el('notice').textContent = town.population() ? 'Extend the streets and zone land for new neighbors.' :
      'Start with a road, a power station beside it and homes along the street.';
  }

  const change = bindSaves(() => town, () => play(false), replace, Sandbox, 'town');
  const newTown = el('new-town') as HTMLDialogElement;
  el('help').onclick = () => { play(false); (el('guide') as HTMLDialogElement).showModal(); };
  el('starter').onclick = () => {
    try {
      change(Sandbox.start());
      newTown.close();
    } catch (error) { el('start-error').textContent = String(error); }
  };
  el('new').onclick = () => { play(false); newTown.showModal(); };
  el('empty').onclick = () => {
    const seed = el('seed') as HTMLInputElement;
    if (!seed.reportValidity()) return;
    try {
      change(Sandbox.empty(seed.valueAsNumber));
      newTown.close();
    } catch (error) { el('start-error').textContent = String(error); }
  };

  tax.oninput = () => {
    try { town.set_tax(tax.valueAsNumber); }
    catch (error) { el('notice').textContent = String(error); }
    refresh();
  };
  el('play').onclick = () => play(!running);
  el('month').onclick = () => {
    play(false);
    town.advance(monthTicks - Number(town.tick()%BigInt(monthTicks)));
    remainder = 0;
    refresh();
  };
  for (const b of speedButtons) b.onclick = () => {
    speed = Number(b.dataset.speed);
    for (const other of speedButtons) other.ariaPressed = String(other===b);
  };
  document.addEventListener('visibilitychange', () => { if (document.hidden) play(false); });
  document.addEventListener('keydown', e => {
    if (e.code === 'Space' && !e.repeat && !document.querySelector('dialog[open]') &&
      (e.target===document.body || e.target===canvas)) {
      e.preventDefault();
      play(!running);
    }
  });

  refresh();
  new ResizeObserver(draw).observe(canvas);
  try {
    chart = await Chart.open(canvas);
    draw();
  } catch (error) { mapError(error); }
  document.body.inert = false;
}
start().catch(error=>{el('loading').textContent=String(error);});
