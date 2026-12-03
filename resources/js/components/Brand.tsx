import { Link } from '@inertiajs/react';

export default function Brand() {
    return (
        <Link href="/" className="lab-brand" aria-label="RustLab home">
            <img src="/rust-logo.svg" alt="" width={40} height={40} />
            <strong>Rust<span>Lab</span></strong>
            <small>UNOFFICIAL PLAYGROUND</small>
        </Link>
    );
}
