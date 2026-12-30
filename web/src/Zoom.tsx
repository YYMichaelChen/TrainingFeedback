import { useEffect, useRef, useState, type ReactNode } from 'react';

export function Zoom({ children, caption }: { children: ReactNode; caption: string }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [factor, zoom] = useState<number | null>(null);
  const [size, resize] = useState({ width: 0, height: 0, src: '' });
  const drag = useRef<{ x: number; y: number } | null>(null);
  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    const closed = () => { zoom(null); resize({ width: 0, height: 0, src: '' }); drag.current = null; };
    node.addEventListener('close', closed);
    return () => node.removeEventListener('close', closed);
  }, []);
  const [ready, setReady] = useState(false);
  const [fitPercent, setFitPercent] = useState(0);
  useEffect(() => {
    const view = dialog.current?.querySelector<HTMLElement>('.canvas');
    if (!view || !size.width) return;
    const observer = new ResizeObserver(() => setFitPercent(Math.round(100 * Math.min(view.clientWidth / size.width, view.clientHeight / size.height))));
    observer.observe(view);
    function wheel(event: WheelEvent) {
      event.preventDefault();
      if (event.deltaY) adjust(event.deltaY < 0 ? 1.15 : 1 / 1.15);
    }
    view.addEventListener('wheel', wheel, { passive: false });
    return () => { observer.disconnect(); view.removeEventListener('wheel', wheel); };
  }, [size, factor]);
  function adjust(scale: number) {
    const view = dialog.current?.querySelector('.canvas');
    if (!view || !size.width) return;
    const fit = Math.min(view.clientWidth / size.width, view.clientHeight / size.height);
    const next = Math.max(.1, Math.min(8, (factor ?? fit) * scale));
    const ratio = next / (factor ?? fit);
    const x = (view.scrollLeft + view.clientWidth / 2) * ratio - view.clientWidth / 2;
    const y = (view.scrollTop + view.clientHeight / 2) * ratio - view.clientHeight / 2;
    zoom(next);
    requestAnimationFrame(() => view.scrollTo(x, y));
  }
  return <figure>
    <button onLoadCapture={() => setReady(true)} onErrorCapture={() => setReady(false)} className="imageButton" aria-label="放大示意图" onClick={e => {
      const img = e.currentTarget.querySelector('img');
      if (!img?.naturalWidth) return;
      resize({ width: img.naturalWidth, height: img.naturalHeight, src: img.currentSrc });
      dialog.current?.showModal();
    }}>{children}</button>
    <figcaption>{caption}{ready && ' · 点击图片放大'}</figcaption>
    <dialog ref={dialog} aria-label={caption}>
      <div className="row">
        <button onClick={() => dialog.current?.close()}>关闭</button>
        <button onClick={() => zoom(null)}>适应窗口</button>
        <button onClick={() => zoom(1)}>原尺寸</button>
        <button onClick={() => adjust(.8)}>缩小</button><button onClick={() => adjust(1.25)}>放大</button>
        {factor ? Math.round(factor * 100) : fitPercent}%
      </div>
      <div className="canvas" onDoubleClick={() => zoom(factor === 1 ? null : 1)} onPointerDown={e => {
        const el = e.currentTarget;
        el.setPointerCapture(e.pointerId);
        drag.current = { x: e.clientX + el.scrollLeft, y: e.clientY + el.scrollTop };
      }} onLostPointerCapture={() => { drag.current = null; }} onPointerMove={e => {
        if (drag.current) e.currentTarget.scrollTo(drag.current.x - e.clientX, drag.current.y - e.clientY);
      }}>
        <div style={factor ? { width: factor * size.width, height: factor * size.height } : { height: '100%' }}>
          {size.src && <img src={size.src} alt={caption} />}
        </div>
      </div>
    </dialog>
  </figure>;
}
