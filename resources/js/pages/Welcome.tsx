import { useState } from 'react';
import { Link } from '@inertiajs/react';

type Demo = 'version' | 'database' | 'cache' | 'validation' | 'crud' | 'file' | 'event' | 'job' | 'queue' | 'workflow' | 'upload' | 'scheduler' | 'mail' | 'broadcast';
type Result = { status: number; ms: number; body: unknown };
const demos: { id: Demo; title: string; description: string; path: string }[] = [
    { id: 'version', title: 'HTTP & routing', description: 'Read the framework version from a real JSON endpoint.', path: '/api/version' },
    { id: 'database', title: 'Database & ORM', description: 'Execute a model aggregate against PostgreSQL.', path: '/api/lab/database' },
    { id: 'cache', title: 'Cache', description: 'Run twice within one minute and compare the token.', path: '/api/lab/cache' },
    { id: 'validation', title: 'Typed validation', description: 'Send valid or invalid form data to Rust.', path: '/api/lab/validate' },
    { id: 'crud', title: 'ORM CRUD', description: 'Create, read, update and delete a synthetic note.', path: '/api/lab/crud' },
    { id: 'file', title: 'File storage', description: 'Write, read, verify and delete a temporary file.', path: '/api/lab/file' },
    { id: 'event', title: 'Events and listeners', description: 'Dispatch a framework event to its registered listener.', path: '/api/lab/event' },
    { id: 'job', title: 'Synchronous job', description: 'Run a report job immediately and verify its output.', path: '/api/lab/job' },
    { id: 'queue', title: 'Background queue', description: 'Dispatch a report job and return its job identifier.', path: '/api/lab/queue' },
    { id: 'workflow', title: 'Durable workflow', description: 'Start a two-step workflow and return its run identifier.', path: '/api/lab/workflow' },
    { id: 'upload', title: 'Image upload', description: 'Validate a demo image up to 1 MB, store it temporarily and delete it.', path: '/api/lab/upload' },
    { id: 'scheduler', title: 'Task scheduling', description: 'Read the minute-by-minute scheduler heartbeat. Start schedule:work locally.', path: '/api/lab/scheduler' },
    { id: 'mail', title: 'Mail transport', description: 'Send a synthetic message to the log transport only.', path: '/api/lab/mail' },
    { id: 'broadcast', title: 'Broadcasting', description: 'Publish a public synthetic event through the configured broadcast driver. Log driver does not deliver to browsers.', path: '/api/lab/broadcast' },
];
const backlog = ['Notifications', 'Spatie packages', 'Localization', 'Browser WebSocket subscription'];

export default function Welcome({ laravelVersion }: { laravelVersion: string }) {
    const [dark, setDark] = useState(true);
    const [name, setName] = useState('Demo');
    const [email, setEmail] = useState('demo@example.com');
    const [image, setImage] = useState<File | null>(null);
    const [busy, setBusy] = useState<Demo | null>(null);
    const [results, setResults] = useState<Partial<Record<Demo, Result>>>({});
    const [errors, setErrors] = useState<Partial<Record<Demo, string>>>({});

    async function run(id: Demo, path: string) {
        if (busy) return;
        setBusy(id);
        setErrors(previous => ({ ...previous, [id]: undefined }));
        const start = performance.now();
        const upload = new FormData();
        if (image) upload.append('image', image);
        try {
            const response = await fetch(path, {
                method: ['version', 'database', 'cache', 'scheduler'].includes(id) ? 'GET' : 'POST',
                headers: { Accept: 'application/json', ...(id === 'validation' ? { 'Content-Type': 'application/json' } : {}) },
                body: id === 'validation' ? JSON.stringify({ name, email }) : id === 'upload' ? upload : undefined,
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
                <h2>Account experiment</h2>
                <section className="lab-card">
                    <h3>Session authentication</h3>
                    <p className="lab-muted">Register, sign in and visit a protected page with the Laravel session guard.</p>
                    <div className="flex flex-wrap gap-4 mt-4"><Link href="/register">Register</Link><Link href="/login">Sign in</Link><Link href="/account">Protected account</Link><Link href="/notes">My notes — CRUD & pagination</Link></div>
                </section>
                <h2>Experiments</h2>
                <div className="lab-grid">{demos.map(demo => {
                    const result = results[demo.id];
                    return <section className="lab-card" key={demo.id}>
                        <div className="lab-kicker">{['version', 'database', 'cache', 'scheduler'].includes(demo.id) ? 'GET' : 'POST'} {demo.path}</div>
                        <h3>{demo.title}</h3><p className="lab-muted">{demo.description}</p>
                        <form onSubmit={event => { event.preventDefault(); void run(demo.id, demo.path); }}>
                            {demo.id === 'validation' && <div className="lab-fields"><label>Name<input value={name} onChange={event => setName(event.target.value)} maxLength={100}/></label><label>Email<input value={email} onChange={event => setEmail(event.target.value)}/></label></div>}
                            {demo.id === 'upload' && <label className="lab-fields">Choose a synthetic image<input type="file" accept="image/*" onChange={event => setImage(event.target.files?.[0] ?? null)} /></label>}
                            <button className="lab-run" disabled={busy !== null || (demo.id === 'upload' && !image)} type="submit">{busy === demo.id ? 'Running…' : 'Run experiment'}</button>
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
