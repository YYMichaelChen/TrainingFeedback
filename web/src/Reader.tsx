import { useEffect, useState } from 'react';
import { getExercise, listExercises, message, resolveImage, type ExerciseCard, type ExerciseDetail, type ImageRef } from './desktop';

export function Picture({ image, alt }: { image: ImageRef; alt: string }) {
  const [source, setSource] = useState<string>();
  const [reason, setReason] = useState('');
  useEffect(() => {
    let disposed = false;
    let release: (() => void) | undefined;
    setSource(undefined);
    setReason('');
    resolveImage(image).then(result => {
      if ('url' in result) {
        if (disposed) return result.release();
        release = result.release;
        setSource(result.url);
      } else if (!disposed) setReason(result.reason);
    });
    return () => { disposed = true; release?.(); };
  }, [image]);
  return reason || !source ? <span role="status">{reason || '正在读取图片…'}</span> :
    <img src={source} alt={alt} onError={() => setReason('图片损坏，请参考文字指导。')} />;
}

export function Guidance({ detail: d }: { detail: ExerciseDetail }) {
  return <article className="split">
    <figure><Picture image={d.original} alt={d.caption} /><figcaption>{d.caption}</figcaption></figure>
    <section className="stack">
      <h2>{d.name}</h2><p>{d.purpose}</p>
      <h3>起始姿势</h3><p>{d.startingPosition}</p>
      <ol>{d.steps.map(s => <li key={s.order}>{s.text}</li>)}</ol>
      <p>呼吸：{d.breathing}</p><p>计数：{d.counting}</p>
      <p>常见错误：{d.commonCompensations.join('；')}</p>
      <p className="danger">停止条件：{d.stopCriteria.join('；')}</p>
    </section>
  </article>;
}

export function Library({ token }: { token: string }) {
  const [cards, setCards] = useState<ExerciseCard[]>([]);
  const [detail, setDetail] = useState<ExerciseDetail>();
  const [selected, select] = useState('');
  const [error, setError] = useState('');
  useEffect(() => {
    let active = true;
    setError('');
    setDetail(undefined);
    const pending = selected ? getExercise(token, selected).then(d => { if (active) setDetail(d); }) :
      listExercises({ rootToken: token, query: '', area: null, cursor: null, limit: 50 })
        .then(page => { if (active) setCards(page.items); });
    pending.catch(e => { if (active) setError(message(e)); });
    return () => { active = false; };
  }, [token, selected]);
  return <div className="stack">
    {error && <p role="alert">{error}</p>}
    {selected ? <><div><button onClick={() => select('')}>返回动作库</button></div>
      {detail && <Guidance detail={detail} />}</> : <div className="cards">
      {cards.map(card => <button className="card" key={card.exerciseRef} onClick={() => select(card.exerciseRef)}>
        <Picture image={card.thumbnail} alt={card.name} />
        <strong>{card.name}</strong><span className="muted">{card.primaryAreas.join('、')} · {card.position}</span>
      </button>)}
    </div>}
  </div>;
}
