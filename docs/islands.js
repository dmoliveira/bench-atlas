// The ordinary map and all six links work independently of this viewer.
(() => {
  const ocean = document.getElementById('ocean');
  const toggle = document.getElementById('dimension');
  const controls = document.getElementById('turn');
  const canvas = document.createElement('canvas');
  canvas.setAttribute('aria-hidden', 'true');
  let view, active = false, angle = 0, frame, drag;

  function display(enabled) {
    active = enabled;
    toggle.lastElementChild.textContent = active ? '2D map' : '3D view';
    controls.hidden = canvas.hidden = !active;
    ocean.classList.toggle('sculpted', active);
    if (active) view.resize();
    else cancelAnimationFrame(frame);
  }

  function fallback() {
    display(false);
    toggle.hidden = true;
    document.getElementById('map-status').textContent = '3D is unavailable here. Use the illustrated map instead.';
  }

  toggle.hidden = false;
  toggle.onclick = async () => {
    if (view) return display(!active);
    toggle.disabled = true;
    toggle.setAttribute('aria-busy', 'true');
    try {
      const context = canvas.getContext('webgl2', {alpha: true, antialias: true});
      if (!context) return fallback();
      await new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = 'vendor/three-187.min.js';
        script.onload = resolve;
        script.onerror = reject;
        document.head.appendChild(script);
      });
      if (context.isContextLost()) return fallback();
      canvas.addEventListener('webglcontextlost', fallback);
      ocean.prepend(canvas);
      view = dioramas(window.AtlasThree, context);
      display(true);
      new ResizeObserver(() => { if (active) view.resize(); }).observe(ocean);
      if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
        angle = -.55;
        turn(.55);
      }
    } catch {
      fallback();
    } finally {
      toggle.disabled = false;
      toggle.removeAttribute('aria-busy');
    }
  };

  // Draw only during an interaction. Horizontal gestures turn all six models
  // on their own axes, so the labels never move away from their subjects.
  function turn(delta) {
    if (!active) return;
    cancelAnimationFrame(frame);
    const origin = angle, start = performance.now();
    const instant = matchMedia('(prefers-reduced-motion: reduce)').matches;
    function step(now) {
      const t = instant ? 1 : Math.min(1, (now - start) / 360);
      angle = origin + delta * (1 - (1 - t) ** 3);
      view.draw();
      if (t < 1) frame = requestAnimationFrame(step);
    }
    step(start);
  }
  controls.firstElementChild.onclick = () => turn(-Math.PI / 4);
  controls.lastElementChild.onclick = () => turn(Math.PI / 4);
  ocean.addEventListener('keydown', event => {
    if (!active || !['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
    event.preventDefault();
    turn((event.key === 'ArrowLeft' ? -1 : 1) * Math.PI / 8);
  });
  ocean.addEventListener('dragstart', event => { if (active) event.preventDefault(); });
  ocean.addEventListener('pointerdown', event => {
    if (!active || event.button !== 0 || !event.isPrimary) return;
    cancelAnimationFrame(frame);
    drag = {id: event.pointerId, start: event.clientX, angle};
  });
  ocean.addEventListener('pointermove', event => {
    if (event.pointerId !== drag?.id) return;
    const distance = event.clientX - drag.start;
    if (!ocean.hasPointerCapture(drag.id)) {
      if (Math.abs(distance) < 6) return;
      ocean.setPointerCapture(drag.id);
    }
    angle = drag.angle + distance * 12 / ocean.clientWidth;
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(view.draw);
  });
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    window.addEventListener(type, event => { if (event.pointerId === drag?.id) drag = null; });
  }

  function dioramas(T, context) {
    const renderer = new T.WebGLRenderer({canvas, context, alpha: true, antialias: true});
    const camera = new T.OrthographicCamera(-6, 6, 4, -4, .1, 30);
    camera.position.z = 12;
    const scene = new T.Scene();
    const sun = new T.DirectionalLight(0xffedcb, 2.3);
    sun.position.set(-5, 7, 4);
    scene.add(sun, new T.AmbientLight(0xe0efff, 1.65));

    const cream = 0xfff1c7, gold = 0xffb334, orange = 0xee611e, ink = 0x103545;
    const teal = 0x008586, pine = 0x035554, leaf = 0x7caf5f, aqua = 0x41cdc2;
    const stone = 0xad7952, sand = 0xf0be76, white = 0xfffdf1, blue = 0x33748c;
    const up = new T.Vector3(0, 1, 0);
    // Bake the flat-shaded parts into one coloured mesh per island, regardless
    // of how many windows, trees or roof tiles it contains.
    let points = [], colors = [];
    function add(geometry, color, x, y, z) {
      const tint = new T.Color(color);
      const pos = geometry.attributes.position;
      for (const i of geometry.index.array) {
        points.push(x + pos.getX(i), y + pos.getY(i), z + pos.getZ(i));
        colors.push(tint.r, tint.g, tint.b);
      }
    }
    function box(color, x, y, z, width, height, depth, slope = 0) {
      add(new T.BoxGeometry(width, height, depth).rotateZ(slope), color, x, y, z);
    }
    function drum(color, x, y, z, radius, height, top = radius, sides = 12) {
      add(new T.CylinderGeometry(top, radius, height, sides), color, x, y, z);
    }
    function oval(color, x, y, z, width, height, depth) {
      add(new T.SphereGeometry(1, 10, 7).scale(width, height, depth), color, x, y, z);
    }
    function rod(color, from, to, radius, tip = radius) {
      const a = new T.Vector3(...from), b = new T.Vector3(...to);
      const mid = a.clone().lerp(b, .5);
      const axis = new T.Quaternion().setFromUnitVectors(up, b.clone().sub(a).normalize());
      const tube = new T.CylinderGeometry(tip, radius, a.distanceTo(b), 10);
      add(tube.applyQuaternion(axis), color, mid.x, mid.y, mid.z);
    }
    function tree(x, z, h, color = pine) {
      drum(stone, x, h * .2, z, .045, h * .4);
      drum(color, x, h * .52, z, h * .27, h * .64, 0, 7);
      drum(color === pine ? teal : color, x, h * .76, z, h * .2, h * .54, 0, 7);
    }
    function shore(index) {
      drum(blue, 0, -.34, 0, 1.79, .04, 1.81, 24);
      drum(aqua, 0, -.29, 0, 1.68, .06, 1.73, 24);
      drum(stone, 0, -.18, 0, 1.43, .25, 1.56);
      drum(sand, 0, -.06, 0, 1.59, .07, 1.54);
      drum(leaf, 0, -.02, 0, 1.49, .065, 1.43);
      for (let i = 0; i < 24; i++) {
        const t = i * Math.PI / 12 + index;
        const r = 1.48 + .065 * Math.sin(i * 8);
        oval([stone, sand, sand, leaf][i % 4], r * Math.cos(t), -.14, r * Math.sin(t),
          .12 + (i % 3) * .035, .08 + (i % 5) * .035, .15);
      }
      for (const sign of [-1, 1]) {
        tree(sign * 1.21, .43, .67);
        tree(sign * 1.03, .74, .45, teal);
        tree(sign * 1.3, -.06, .48);
      }
    }
    function mountain(x, z, r, h) {
      drum(blue, x, h / 2, z, r, h, 0, 7);
      drum(white, x, h * .83, z, r * .38, h * .38, 0, 7);
    }
    function observatory() {
      mountain(-.55, -.5, .89, 1.79);
      mountain(.46, -.64, .78, 1.26);
      tree(-.94, .08, .93);
      tree(.92, -.05, .85);
      drum(cream, 0, .31, .4, .75, .62);
      drum(gold, 0, .64, .4, .78, .09);
      oval(white, 0, .7, .4, .66, .63, .66);
      oval(teal, 0, .71, .4, .19, .65, .68);
      for (let i = 0; i < 12; i++) {
        const t = i * Math.PI / 6;
        drum(ink, .72 * Math.sin(t), .34, .4 + .72 * Math.cos(t), .08, .31);
      }
      rod(ink, [0, .93, .79], [.23, 1.15, 1], .18);
      rod(gold, [.18, 1.11, .94], [.85, 1.68, 1.42], .13, .19);
      rod(orange, [.78, 1.62, 1.37], [.91, 1.73, 1.46], .25);
      rod(ink, [.91, 1.73, 1.46], [.94, 1.76, 1.48], .19);
    }
    function hall(width) {
      box(cream, 0, .13, .4, width, .23, 1.14);
      box(sand, 0, .45, .18, width - .12, .52, .71);
      box(ink, 0, .45, .545, width - .16, .45, .04);
      for (let i = -2; i <= 2; i++) drum(cream, i * width / 5, .53, .78, .075, .58);
      box(cream, 0, .84, .34, width + .05, .14, 1.23);
      for (let j = 0; j < 3; j++) box(sand, 0, .04 * j, 1.26 - .13 * j, .95, .09, .15);
    }
    function bank() {
      for (const [x, h, color] of [[-.88, 1.2, orange], [-.42, 1.54, gold], [0, 1.83, cream], [.43, 1.28, teal], [.9, 1.53, orange]]) {
        box(color, x, h / 2, -.54, .39, h, .62);
        box(sand, x, h + .06, -.54, .26, .14, .4);
        for (let y = .71; y < h; y += .18) {
          box(ink, x, y, -.22, .26, .08, .02);
          box(ink, x, y, -.86, .26, .08, .02);
        }
      }
      drum(gold, 0, 2.02, -.54, .05, .43, .01);
      hall(1.86);
      for (const s of [-1, 1]) {
        box(gold, s * .44, 1.02, .34, .96, .13, 1.18, -s * .27);
        box(cream, s * .45, 1.07, .34, 1.04, .065, 1.26, -s * .27);
      }
      oval(orange, 0, 1, .95, .11, .11, .03);
    }
    function windfarm() {
      mountain(0, -.53, .85, 1.36);
      oval(teal, -.62, .05, -.31, .75, .49, .75);
      oval(leaf, .62, .06, -.25, .72, .53, .78);
      rod(aqua, [0, .045, .01], [-.24, .045, .74], .14);
      rod(aqua, [-.24, .045, .69], [.16, .045, 1.4], .15);
      for (const [x, z, h, tilt] of [[-.74, .09, 1.36, .17], [.63, .04, 1.58, -.44]]) {
        drum(white, x, h / 2, z, .073, h, .04);
        oval(orange, x, h, z + .12, .11, .11, .11);
        for (let n = 0; n < 3; n++) {
          const t = tilt + n * Math.PI * 2 / 3;
          rod(cream, [x, h, z + .12], [x + .71 * Math.sin(t), h + .71 * Math.cos(t), z + .12], .085, .012);
        }
      }
      tree(-.72, .93, .68);
      tree(.57, .67, .91);
      tree(.66, 1.1, .59);
    }
    function market() {
      box(gold, .71, .85, -.24, .16, 1.7, .17);
      box(gold, .77, 1.49, -.24, 1.68, .12, .16);
      box(orange, .21, 1.32, -.24, .37, .26, .35);
      rod(ink, [.71, 1.79, -.24], [1.4, 1.48, -.24], .023);
      rod(ink, [1.32, 1.48, -.24], [1.32, .88, -.24], .018);
      box(orange, 1.32, .77, -.24, .27, .22, .28);
      box(cream, -.5, .57, -.18, 1.01, 1.16, 1);
      box(orange, -.5, 1.19, -.18, 1.14, .18, 1.15);
      box(ink, -.5, .44, .33, .81, .71, .06);
      for (let i = 0; i < 7; i++) {
        const x = -.5 + (i - 3) * .16;
        box(i % 2 ? white : orange, x, .79, .58, .16, .15, .62);
        rod(i % 2 ? white : orange, [x - .08, .69, .87], [x + .08, .69, .87], .081);
      }
      for (const x of [-.98, -.02]) drum(stone, x, .37, .84, .037, .74);
      for (const x of [.38, .84]) box(teal, x, .24, .33, .42, .47, .85);
      box(orange, .6, .64, .38, .89, .32, .71);
      box(sand, -.3, .21, .72, .48, .4, .38);
      for (let i = 0; i < 6; i++) box(pine, .235 + i * .145, .24, .76, .034, .41, .02);
      for (let i = 0; i < 3; i++) box(ink, -.8 + i * .3, 1, .326, .15, .2, .04);
      box(stone, -.3, .21, .72, .09, .412, .393);
    }
    function library() {
      hall(1.75);
      for (const s of [-1, 1]) {
        tree(1.15 * s, -.34, 1.33);
        tree(.78 * s, -.76, 1.62, teal);
        box(orange, s * .54, 1.1, .27, 1.16, .14, 1.24, s * .24);
        for (let i = 0; i < 4; i++) {
          box(i % 2 ? white : sand, s * .51, 1.24 + i * .079, .29, 1.04, .075, 1.12, s * (.245 - .025 * i));
        }
        for (let i = 0; i < 5; i++) box(stone, s * .51, 1.518, -.08 + i * .18, .72, .012, .03, s * .17);
      }
      box(orange, 0, 1.32, .88, .088, .43, .04);
    }
    function cameraHill() {
      const body = 0x285360;
      drum(sand, -.15, .035, .22, .91, .08);
      for (let i = 0; i < 3; i++) {
        const t = i * Math.PI * 2 / 3;
        rod(stone, [-.15, 1, .22], [Math.sin(t) * .78 - .15, 0, Math.cos(t) * .78 + .22], .09, .057);
      }
      box(gold, -.15, .93, .22, .68, .13, .5);
      box(ink, -.15, 1.28, .22, 1.18, .68, .63);
      box(body, -.15, 1.28, .56, 1, .53, .06);
      for (let i = 0; i < 3; i++) box(ink, -.43, 1.18 + i * .09, .6, .26, .038, .023);
      rod(orange, [.12, 1.27, .58], [.12, 1.27, .62], .116);
      rod(gold, [.39, 1.3, .22], [.65, 1.3, .22], .17);
      rod(ink, [.6, 1.3, .22], [1.06, 1.3, .22], .18, .36);
      rod(gold, [1.06, 1.3, .22], [1.11, 1.3, .22], .37);
      rod(blue, [1.11, 1.3, .22], [1.13, 1.3, .22], .29);
      for (const x of [-.54, .23]) {
        rod(gold, [x, 1.89, .05], [x, 1.89, .39], .37);
        rod(ink, [x, 1.89, .03], [x, 1.89, .42], .32);
        for (let i = 0; i < 5; i++) {
          const t = i * Math.PI * 2 / 5;
          const dx = x + .191 * Math.sin(t), y = 1.89 + .191 * Math.cos(t);
          rod(cream, [dx, y, .02], [dx, y, .43], .073);
        }
      }
      tree(-.94, -.48, 1.23);
      tree(.64, -.62, 1.17);
    }

    const material = new T.MeshLambertMaterial({vertexColors: true});
    const models = [observatory, bank, windfarm, market, library, cameraHill].map((build, i) => {
      points = [];
      colors = [];
      shore(i);
      build();
      const geometry = new T.BufferGeometry();
      geometry.setAttribute('position', new T.Float32BufferAttribute(points, 3));
      geometry.setAttribute('color', new T.Float32BufferAttribute(colors, 3));
      geometry.computeVertexNormals();
      const object = new T.Mesh(geometry, material);
      const stand = new T.Group();
      stand.position.set(4 * (i % 3 - 1), i < 3 ? 1.6 : -2.4, 0);
      stand.rotation.x = .39;
      stand.add(object);
      scene.add(stand);
      return object;
    });
    function draw() {
      models.forEach((model, i) => { model.rotation.y = angle + (i % 2 ? -.35 : .32); });
      renderer.render(scene, camera);
    }
    function resize() {
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
      renderer.setSize(ocean.clientWidth, ocean.clientHeight, false);
      draw();
    }
    return {draw, resize};
  }
})();
