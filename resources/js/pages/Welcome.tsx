import { useState } from 'react';

type Demo = 'version' | 'database' | 'cache' | 'validation';
type Result = { status: number; ms: number; body: unknown };
const demos: { id: Demo; title: string; description: string; path: string }[] = [
    { id: 'version', title: 'HTTP & routing', description: 'Read the framework version from a real JSON endpoint.', path: '/api/version' },
    { id: 'database', title: 'Database & ORM', description: 'Execute a model aggregate against PostgreSQL.', path: '/api/lab/database' },
    { id: 'cache', title: 'Cache', description: 'Run twice within one minute and compare the token.', path: '/api/lab/cache' },
    { id: 'validation', title: 'Typed validation', description: 'Send valid or invalid form data to Rust.', path: '/api/lab/validate' },
];
const backlog = ['Authentication & authorization', 'CRUD & relationships', 'Queues & scheduling', 'Events & WebSockets', 'Durable workflows', 'Storage & uploads', 'Mail & notifications', 'Spatie packages', 'Localization', 'Load testing'];

export default function Welcome({ laravelVersion }: { laravelVersion: string }) {
    const [dark, setDark] = useState(true);
    const [name, setName] = useState('Demo');
    const [email, setEmail] = useState('demo@example.com');
    const [busy, setBusy] = useState<Demo | null>(null);
    const [results, setResults] = useState<Partial<Record<Demo, Result>>>({});
    const [errors, setErrors] = useState<Partial<Record<Demo, string>>>({});

    async function run(id: Demo, path: string) {
        if (busy) return;
        setBusy(id);
        setErrors(previous => ({ ...previous, [id]: undefined }));
        const start = performance.now();
        try {
            const response = await fetch(path, {
                method: id === 'validation' ? 'POST' : 'GET',
                headers: { Accept: 'application/json', ...(id === 'validation' ? { 'Content-Type': 'application/json' } : {}) },
                body: id === 'validation' ? JSON.stringify({ name, email }) : undefined,
                cache: 'no-store',
            });
            const text = await response.text();
            let body: unknown = text;
            try { body = JSON.parse(text); } catch { /* preserve non-JSON response */ }
            setResults(previous => ({ ...previous, [id]: { status: response.status, ms: Math.round(performance.now() - start), body } }));
        } catch (error) {
            setErrors(previous => ({ ...previous, [id]: error instanceof Error ? error.message : 'Request failed' }));
        } finally { setBusy(null); }
    }

    return (
        <div className={dark ? 'lab dark' : 'lab'}>
            <header className="lab-header"><div><strong>Rust<span>Lab</span></strong><small> / Laravel Rust playground</small></div><button onClick={() => setDark(value => !value)}>{dark ? 'Light mode' : 'Dark mode'}</button></header>
            <main className="lab-main">
                <div className="lab-kicker">EXPERIMENT 001 · AI BUILT</div>
                <h1>Explore the framework.<br/><span>Run the real code.</span></h1>
                <p className="lab-muted">An interactive laboratory for Laravel Rust. Every experiment sends a real request; pending features are explicitly marked.</p>
                <div className="lab-stats"><div><small>Framework</small><strong>v{laravelVersion}</strong></div><div><small>Available demos</small><strong>{demos.length}</strong></div><div><small>Pending modules</small><strong>{backlog.length}</strong></div></div>
                <h2>Experiments</h2>
                <div className="lab-grid">{demos.map(demo => {
                    const result = results[demo.id];
                    return <section className="lab-card" key={demo.id}>
                        <div className="lab-kicker">{demo.id === 'validation' ? 'POST' : 'GET'} {demo.path}</div>
                        <h3>{demo.title}</h3><p className="lab-muted">{demo.description}</p>
                        <form onSubmit={event => { event.preventDefault(); void run(demo.id, demo.path); }}>
                            {demo.id === 'validation' && <div className="lab-fields"><label>Name<input value={name} onChange={event => setName(event.target.value)} maxLength={100}/></label><label>Email<input value={email} onChange={event => setEmail(event.target.value)}/></label></div>}
                            <button className="lab-run" disabled={busy !== null} type="submit">{busy === demo.id ? 'Running…' : 'Run experiment'}</button>
                        </form>
                        {errors[demo.id] && <p role="alert">{errors[demo.id]}</p>}
                        {result && <div aria-live="polite"><p className="lab-result">HTTP {result.status} · {result.ms} ms (browser round trip)</p><pre>{JSON.stringify(result.body, null, 2)}</pre></div>}
                    </section>;
                })}</div>
                <h2>Next experiments</h2><div className="lab-backlog">{backlog.map(item => <div key={item}>{item}<span>Planned</span></div>)}</div>
                <footer><a href="https://laravel.com/rust/docs">Laravel Rust documentation</a> · Experimental, local use only</footer>
            </main>
        </div>
    );
}
