import { Head, Link } from '@inertiajs/react';
import { CheckCircle2Icon, PrinterIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { PublicLayout } from '@/layouts/PublicLayout';
import { type FolioSummary, type RoomType, formatCurrency, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface ConfirmationProps {
    booking: {
        id: number;
        booking_code: string;
        status: string;
        check_in_date: string;
        check_out_date: string;
        adults: number;
        children: number;
        total_amount: string;
        special_requests: string | null;
        guest_name: string;
        guest_email: string;
        room_type: RoomType;
    };
    folio: FolioSummary;
}

export default function BookingConfirmation({ booking, folio }: ConfirmationProps) {
    return (
        <PublicLayout>
            <Head title={`Booking ${booking.booking_code} · The Aurelia Grand Hotel`} />
            <div className="mx-auto max-w-3xl px-4 py-10 sm:px-6">
                <Card>
                    <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-4">
                        <div className="space-y-1">
                            <div className="flex items-center gap-2 text-emerald-600 dark:text-emerald-400">
                                <CheckCircle2Icon className="size-5" />
                                <span className="text-sm font-medium">Reservation Confirmed</span>
                            </div>
                            <CardTitle className="text-2xl">{booking.booking_code}</CardTitle>
                            <CardDescription>
                                Prepared for {booking.guest_name} ({booking.guest_email})
                            </CardDescription>
                        </div>
                        <div className="flex items-center gap-2">
                            <Badge variant="outline" className={statusBadgeClass(booking.status)}>
                                {humanizeEnum(booking.status)}
                            </Badge>
                            <Button type="button" variant="outline" size="sm" onClick={() => window.print()}>
                                <PrinterIcon className="mr-1.5 size-4" />
                                Print
                            </Button>
                        </div>
                    </CardHeader>
                    <CardContent className="space-y-6">
                        <div className="grid grid-cols-2 gap-4 rounded-lg border bg-muted/30 p-4 text-sm sm:grid-cols-4">
                            <div>
                                <div className="text-xs text-muted-foreground">Suite Category</div>
                                <div className="font-medium">{booking.room_type.name}</div>
                            </div>
                            <div>
                                <div className="text-xs text-muted-foreground">Check-In</div>
                                <div className="font-medium">{booking.check_in_date}</div>
                            </div>
                            <div>
                                <div className="text-xs text-muted-foreground">Check-Out</div>
                                <div className="font-medium">{booking.check_out_date}</div>
                            </div>
                            <div>
                                <div className="text-xs text-muted-foreground">Guests</div>
                                <div className="font-medium">
                                    {booking.adults} Adults, {booking.children} Children
                                </div>
                            </div>
                        </div>

                        {booking.special_requests && (
                            <div className="text-sm">
                                <span className="font-medium">Special Requests: </span>
                                <span className="text-muted-foreground">{booking.special_requests}</span>
                            </div>
                        )}

                        <div className="space-y-2 text-sm">
                            <h3 className="font-medium">Folio Summary</h3>
                            {folio.items
                                .filter((i) => !i.is_voided)
                                .map((item) => (
                                    <div key={item.id} className="flex justify-between py-1">
                                        <span>{item.description}</span>
                                        <span className="tabular-nums">{formatCurrency(item.total_amount)}</span>
                                    </div>
                                ))}
                            <Separator />
                            <div className="flex justify-between font-semibold">
                                <span>Total Balance Due</span>
                                <span className="tabular-nums">{formatCurrency(folio.balance_due)}</span>
                            </div>
                        </div>

                        <div className="flex flex-wrap justify-between gap-2 pt-2">
                            <Button variant="outline" asChild>
                                <Link href="/">Book Another Room</Link>
                            </Button>
                            <Button asChild>
                                <Link href="/my-bookings">View My Bookings</Link>
                            </Button>
                        </div>
                    </CardContent>
                </Card>
            </div>
        </PublicLayout>
    );
}
