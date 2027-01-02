import { redirect } from 'react-router';

export const loader = () => redirect('/');
export const deadLoader = () => 1;
export default function Home() { return null; }
