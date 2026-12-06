import { Link, usePage } from '@inertiajs/react';
import { Building2Icon, CalendarCheck2Icon, LayoutDashboardIcon, LogOutIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { FlashToaster, ThemeToggle } from '@/components/flash-toaster';
import { Button } from '@/components/ui/button';
import type { SharedProps } from '@/types/hotel';

export function PublicLayout({ children }: { children: ReactNode }) {
    const { props } = usePage<SharedProps>();
    const user = props.auth?.user ?? null;

    return (
        <div className="flex min-h-screen flex-col bg-background text-foreground">
            <FlashToaster />
            <header className="sticky top-0 z-40 border-b bg-background/90 backdrop-blur">
                <div className="mx-auto flex h-16 max-w-7xl items-center justify-between gap-4 px-4 sm:px-6">
                    <Link href="/" className="flex items-center gap-2.5 font-semibold tracking-tight">
                        <span className="flex size-8 items-center justify-center rounded-md bg-primary text-primary-foreground">
                            <Building2Icon className="size-4" />
                        </span>
                        <div className="leading-tight">
                            <span className="block text-sm font-semibold">The Aurelia Grand</span>
                            <span className="block text-[11px] font-normal text-muted-foreground">
                                Hotel & Residences
                            </span>
                        </div>
                    </Link>

                    <nav className="flex items-center gap-2">
                        <ThemeToggle />
                        {user ? (
                            <>
                                {user.is_staff && (
                                    <Button variant="outline" size="sm" asChild>
                                        <Link href="/admin/dashboard" prefetch>
                                            <LayoutDashboardIcon className="mr-1.5 size-4" />
                                            Operations
                                        </Link>
                                    </Button>
                                )}
                                <Button variant="ghost" size="sm" asChild>
                                    <Link href="/my-bookings" prefetch>
                                        <CalendarCheck2Icon className="mr-1.5 size-4" />
                                        My Bookings
                                    </Link>
                                </Button>
                                <Button variant="outline" size="sm" asChild>
                                    <Link href="/logout" method="post" as="button">
                                        <LogOutIcon className="mr-1.5 size-4" />
                                        Sign Out
                                    </Link>
                                </Button>
                            </>
                        ) : (
                            <>
                                <Button variant="ghost" size="sm" asChild>
                                    <Link href="/login">Sign In</Link>
                                </Button>
                                <Button size="sm" asChild>
                                    <Link href="/register">Create Account</Link>
                                </Button>
                            </>
                        )}
                    </nav>
                </div>
            </header>

            <main className="flex-1">{children}</main>

            <footer className="border-t bg-muted/30 py-8">
                <div className="mx-auto flex max-w-7xl flex-col items-start justify-between gap-4 px-4 text-xs text-muted-foreground sm:flex-row sm:items-center sm:px-6">
                    <p>The Aurelia Grand Hotel · Jl. Jenderal Sudirman Kav. 52, Jakarta</p>
                    <p>Powered by Laravel Rust · 24/7 Front Desk Concierge</p>
                </div>
            </footer>
        </div>
    );
}
