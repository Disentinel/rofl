import { NextResponse } from 'next/server';

export const dynamic = 'force-dynamic';
export function GET() { return NextResponse.json(1); }
export function deadGet() { return 2; }
