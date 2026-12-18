import { bindSaves } from './saves';
import init, { Chart, Game } from './generated/ebbstreet_web';

const byId = (id: string) => document.getElementById(id)!;
const buttons = (selector: string) => document.querySelectorAll<HTMLButtonElement>(selector);

function set(id: string, value: string | number | bigint) {
  const el = byId(id);
  if (el.textContent !== String(value)) el.textContent = String(value);
}

async function start() {
  await init();
  let game = Game.start();
  let proposed: Game | undefined;
  let plan = '';
  let tracing = false;
  let running = false;
  let speed = 1;
  let last = 0;
  let frameId = 0;
  let accumulator = 0;

  let chart: Chart | undefined;
  const canvas = byId('chart') as HTMLCanvasElement;
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  function chartError(err: unknown) {
    console.error(err);
    chart = undefined;
    set('loading', 'Chart unavailable. Enable WebGPU or WebGL2. You can still play using the planning tools.');
    byId('loading').hidden = false;
  }

  function draw() {
    if (!chart) return;
    try {
      const scale = Math.min(2, window.devicePixelRatio);
      const width = Math.round(canvas.clientWidth * scale);
      const height = Math.round(canvas.clientHeight * scale);
      if (canvas.width !== width) canvas.width = width;
      if (canvas.height !== height) canvas.height = height;
      const seconds = reducedMotion.matches ? 0 : (Number(game.tick() % 36000n) / 10 + accumulator / 1000);
      chart.draw(proposed ?? game, seconds);
      byId('loading').hidden = true;
    } catch (err) { chartError(err); }
  }

  new ResizeObserver(draw).observe(canvas);
  Chart.open(canvas).then(instance => { chart = instance; draw(); }).catch(chartError);

  function route(city: Game) {
    const floods = city.built('lane');
    const ferry = city.built('ferry');
    const toShore = 'M170 254 V300 H350';
    const crossing = ferry ? 'V334 H610 V300' : 'H610';
    byId('route-line').setAttribute('d', floods ? toShore : toShore + crossing + 'H661 V264');
    byId('flooded').style.display = floods ? '' : 'none';
    byId('local-route').style.display = city.built('homes') ? '' : 'none';
    const crew = city.workers(true);
    const reason = floods
      ? 'The lane floods. ' + (crew ? 'Only the ' + crew + ' bakers living by the ovens can work.' : 'No bakers can cross from the west bank at high tide.')
      : !city.delivery() ? 'The causeway lets ' + crew + ' bakers work but blocks the flour barge.'
      : ferry ? 'With the ferry, ' + crew + ' bakers can work at high tide. Barges still get through.'
      : 'The bridge lets ' + crew + ' bakers work while barges pass underneath.';
    set('reason', reason);
  }

  function trace(next: boolean) {
    tracing = next;
    if (tracing) play(false);
    byId('commute').hidden = !tracing;
    for (const pin of buttons('.pin')) pin.ariaPressed = String(tracing);
    update();
  }

  function update() {
    const projected = proposed ?? game;
    set('money', game.money());
    set('flour', game.flour());
    set('loaves', game.loaves());
    set('shifts', game.shifts());
    (byId('bread-bar') as HTMLProgressElement).value = Number(game.loaves());
    (byId('shift-bar') as HTMLProgressElement).value = Number(game.shifts());
    set('cycle', 'Cycle ' + game.cycle() + (game.result() === undefined ? ' of 10' : ''));
    set('outcome', game.result() === undefined ? 'Keep the ovens lit' : game.result() ? 'Challenge complete' : 'Challenge missed');
    set('low', projected.workers(false));
    set('high', projected.workers(true));
    set('delivery', projected.delivery());
    set('upkeep', projected.upkeep());
    let existing = '';
    let title = '';
    for (const button of buttons('[data-plan]')) {
      const id = button.dataset.plan!;
      const built = game.built(id);
      const label = id === 'lane' ? 'Tidal lane' : button.ariaLabel!;
      if (built && id !== 'homes') existing = label;
      if (id === plan) title = label;
      button.ariaPressed = String(plan === id);
      button.disabled = built;
      if (id === 'lane') button.hidden = built;
      button.querySelector('.cost')!.textContent = built ? 'Built' : String(Game.cost(id));
    }
    set('plan', plan ? title + ' · Preview' : existing);
    byId('confirm').hidden = !proposed;
    byId('preview').hidden = !proposed;
    if (proposed) set('build', 'Build for ' + Game.cost(plan) + ' coins');
    if (tracing) route(projected);
    else set('reason', !projected.delivery() ? 'The causeway blocks flour deliveries.'
      : !projected.workers(true) ? 'Bakers cannot reach the ovens at high tide.'
      : 'Both shifts have workers and a clear shipping channel.');
  }

  function preview(name: string) {
    proposed?.free();
    proposed = undefined;
    plan = '';
    if (name) {
      play(false);
      try {
        proposed = game.preview(name);
        plan = name;
      } catch (error) {
        update();
        draw();
        set('reason', String(error));
        return;
      }
    }
    update();
    draw();
  }

  function clock() {
    set('tide', game.high() ? 'High tide' : 'Low tide');
    set('remaining', (game.remaining() / 10).toFixed(1) + 's');
  }

  function advance(steps: number) {
    const crossed = steps >= game.remaining();
    const playing = game.result() === undefined;

    game.advance(steps);
    if (playing && game.result() !== undefined) {
      accumulator = 0;
      play(false);
    }
    if (crossed) update();
    clock();
  }

  function frame(now: number) {
    if (!running) return;
    accumulator += Math.max(0, now - last) * speed;
    last = now;
    // Bound work in one frame. Outstanding steps remain in the accumulator.
    const steps = Math.min(160, Math.floor(accumulator / 100));
    accumulator -= steps * 100;
    if (steps) advance(steps);
    if (steps || !reducedMotion.matches) draw();
    if (running) frameId = requestAnimationFrame(frame);
  }

  function play(next: boolean) {
    if (next === running) return;
    running = next;
    byId('play').ariaLabel = running ? 'Pause' : 'Play';
    if (running) {
      if (proposed) preview('');
      last = performance.now();
      frameId = requestAnimationFrame(frame);
    } else cancelAnimationFrame(frameId);
  }

  function jump(steps: number) {
    play(false);
    if (proposed) preview('');
    advance(steps);
    draw();
  }

  for (const button of buttons('[data-plan]')) {
    button.onclick = () => preview(plan === button.dataset.plan ? '' : button.dataset.plan!);
  }
  for (const pin of buttons('.pin')) pin.onclick = () => trace(!tracing);
  canvas.onclick = event => {
    // Bakery outline in the shared chart's 960 × 600 coordinates.
    const bounds = canvas.getBoundingClientRect();
    const x = (event.clientX - bounds.left) * 960 / bounds.width;
    const y = (event.clientY - bounds.top) * 600 / bounds.height;
    if (x >= 606 && x <= 718 && y >= 181 && y <= 269) trace(!tracing);
  };
  byId('cancel').onclick = () => preview('');
  byId('build').onclick = () => {
    if (!proposed) return;
    game.free();
    game = proposed;
    proposed = undefined;
    preview('');
  };
  bindSaves(() => game, () => { play(false); preview(''); }, next => {
    game.free();
    game = next;
    accumulator = 0;
    update();
    clock();
    draw();
  }, Game, 'challenge');
  byId('step').onclick = () => jump(1);
  byId('skip').onclick = () => jump(game.remaining());
  byId('help').onclick = () => {
    play(false);
    (byId('guide') as HTMLDialogElement).showModal();
  };
  byId('play').onclick = () => play(!running);
  const speeds = buttons('[data-speed]');
  for (const button of speeds) {
    button.onclick = () => {
      speed = Number(button.dataset.speed);
      for (const other of speeds) other.ariaPressed = String(other === button);
    };
  }
  document.addEventListener('keydown', event => {
    if (event.code === 'Space' && event.target === document.body && !document.querySelector("dialog[open]") && !event.repeat) {
      event.preventDefault();
      play(!running);
    }
    if (event.key === 'Escape' && !document.querySelector('dialog[open]')) {
      if (proposed) preview('');
      else if (tracing) trace(false);
    }
  });
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) play(false);
  });
  update();
  clock();
  document.body.inert = false;
}
start().catch(error => {
  set('loading', 'Unable to load Ebbstreet. Refresh the page to try again.');
  console.error(error);
});
