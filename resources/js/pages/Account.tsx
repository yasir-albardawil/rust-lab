import { Link, useForm } from '@inertiajs/react';
import Brand from '../components/Brand';

export default function Account({ mode, name }: { mode: 'login' | 'register' | 'profile'; name?: string }) {
    const registration = mode === 'register';
    const form = useForm({ name: '', email: '', password: '', password_confirmation: '' });
    const logout = useForm({});
    return (
        <div className="lab dark">
            <header className="lab-header">
                <Brand />
                <Link href="/">Experiments</Link>
            </header>
            <main className="lab-main">
                <section className="lab-card max-w-lg mx-auto">
                    <h2>{mode === 'profile' ? 'Authenticated account' : registration ? 'Create a demo account' : 'Sign in'}</h2>
                    {mode === 'profile' ? (
                        <>
                            <p>Welcome, {name}. This page requires a valid Laravel session.</p>
                            <button className="lab-run" onClick={() => logout.post('/logout')} disabled={logout.processing}>Sign out</button>
                        </>
                    ) : (
                        <>
                            <p className="lab-muted">Use fictional data. Never reuse a real password in this playground.</p>
                            <form className="lab-fields" onSubmit={event => {
                                event.preventDefault();
                                form.post(registration ? '/register' : '/login', { onFinish: () => form.reset('password', 'password_confirmation') });
                            }}>
                                {registration && <label>Name<input value={form.data.name} onChange={event => form.setData('name', event.target.value)} autoComplete="name" required /></label>}
                                {registration && form.errors.name && <p role="alert">{form.errors.name}</p>}
                                <label>Email<input type="email" value={form.data.email} onChange={event => form.setData('email', event.target.value)} autoComplete="email" required /></label>
                                {form.errors.email && <p role="alert">{form.errors.email}</p>}
                                <label>Password<input type="password" value={form.data.password} onChange={event => form.setData('password', event.target.value)} autoComplete={registration ? 'new-password' : 'current-password'} required /></label>
                                {form.errors.password && <p role="alert">{form.errors.password}</p>}
                                {registration && <label>Confirm password<input type="password" value={form.data.password_confirmation} onChange={event => form.setData('password_confirmation', event.target.value)} autoComplete="new-password" required /></label>}
                                <button className="lab-run" type="submit" disabled={form.processing}>{registration ? 'Register' : 'Sign in'}</button>
                            </form>
                            <Link href={registration ? '/login' : '/register'}>{registration ? 'Already registered?' : 'Create an account'}</Link>
                        </>
                    )}
                </section>
            </main>
        </div>
    );
}
