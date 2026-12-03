import { Link, useForm } from '@inertiajs/react';
import Brand from '../components/Brand';

type Note = { id: number; title: string };
type Page = { data: Note[]; current_page: number; last_page: number; total: number; prev_page_url: string | null; next_page_url: string | null };

function NoteRow({ note }: { note: Note }) {
    const form = useForm({ title: note.title });
    const removal = useForm({});
    return (
        <section className="lab-card">
            <form className="lab-fields" onSubmit={event => {
                event.preventDefault();
                form.put('/notes/' + note.id, { preserveScroll: true });
            }}>
                <label>Note #{note.id}<input value={form.data.title} onChange={event => form.setData('title', event.target.value)} maxLength={120} required /></label>
                {form.errors.title && <p role="alert">{form.errors.title}</p>}
                <div className="flex gap-2">
                    <button type="submit" disabled={form.processing || removal.processing}>Save</button>
                    <button type="button" disabled={form.processing || removal.processing} onClick={() => {
                        if (window.confirm('Delete this note?')) removal.delete('/notes/' + note.id);
                    }}>Delete</button>
                </div>
            </form>
        </section>
    );
}

export default function Notes({ notes, owner }: { notes: Page; owner: string }) {
    const form = useForm({ title: '' });
    return (
        <div className="lab dark">
            <header className="lab-header"><Brand /><Link href="/account">Account</Link></header>
            <main className="lab-main">
                <h1>My notes</h1>
                <p className="lab-muted">Signed in as {owner}. Notes are scoped to your account on the server.</p>
                <section className="lab-card my-6">
                    <form className="lab-fields" onSubmit={event => {
                        event.preventDefault();
                        form.post('/notes', { onSuccess: () => form.reset() });
                    }}>
                        <label>New note<input value={form.data.title} onChange={event => form.setData('title', event.target.value)} maxLength={120} required /></label>
                        {form.errors.title && <p role="alert">{form.errors.title}</p>}
                        <button type="submit" disabled={form.processing}>Create note</button>
                    </form>
                </section>
                <p className="lab-muted">{notes.total} notes · Page {notes.current_page} of {notes.last_page}</p>
                <div className="lab-grid">{notes.data.map(note => <NoteRow key={note.id} note={note} />)}</div>
                {notes.data.length === 0 && <p className="lab-muted">No notes yet.</p>}
                <nav aria-label="Pagination" className="flex gap-4 mt-6">
                    {notes.prev_page_url && <Link href={notes.prev_page_url}>Previous</Link>}
                    {notes.next_page_url && <Link href={notes.next_page_url}>Next</Link>}
                </nav>
            </main>
        </div>
    );
}
