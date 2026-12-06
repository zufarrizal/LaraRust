import { Head, Link } from '@inertiajs/react';
import { ArrowLeftIcon, PrinterIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { PublicLayout } from '@/layouts/PublicLayout';
import { type FolioSummary, type RoomType, formatCurrency, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface GuestBookingDetailProps {
    booking: {
        id: number;
        booking_code: string;
        status: string;
        check_in_date: string;
        check_out_date: string;
        adults: number;
        children: number;
        guest_name: string;
        guest_email: string;
        guest_phone: string;
        room_type: RoomType;
        room_number: string | null;
        special_requests: string | null;
        folio: FolioSummary;
    };
}

export default function MyBookingShow({ booking }: GuestBookingDetailProps) {
    return (
        <PublicLayout>
            <Head title={`Folio ${booking.booking_code} · The Aurelia Grand Hotel`} />
            <div className="mx-auto max-w-4xl space-y-6 px-4 py-10 sm:px-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <Button variant="ghost" size="sm" asChild>
                        <Link href="/my-bookings">
                            <ArrowLeftIcon className="mr-1.5 size-4" />
                            Back to My Bookings
                        </Link>
                    </Button>
                    <Button type="button" variant="outline" size="sm" onClick={() => window.print()}>
                        <PrinterIcon className="mr-1.5 size-4" />
                        Print Receipt
                    </Button>
                </div>

                <Card>
                    <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-4">
                        <div>
                            <CardTitle>{booking.booking_code}</CardTitle>
                            <CardDescription>
                                {booking.room_type.name}
                                {booking.room_number ? ` · Room ${booking.room_number}` : ''} · {booking.check_in_date}{' '}
                                to {booking.check_out_date}
                            </CardDescription>
                        </div>
                        <Badge variant="outline" className={statusBadgeClass(booking.status)}>
                            {humanizeEnum(booking.status)}
                        </Badge>
                    </CardHeader>
                    <CardContent className="space-y-6">
                        <div>
                            <h3 className="mb-2 text-sm font-medium">Itemized Charges</h3>
                            <div className="overflow-hidden rounded-md border">
                                <Table>
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead>Date</TableHead>
                                            <TableHead>Description</TableHead>
                                            <TableHead className="text-right">Qty</TableHead>
                                            <TableHead className="text-right">Total</TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        {booking.folio.items
                                            .filter((i) => !i.is_voided)
                                            .map((item) => (
                                                <TableRow key={item.id}>
                                                    <TableCell>{item.posted_date}</TableCell>
                                                    <TableCell>{item.description}</TableCell>
                                                    <TableCell className="text-right">{item.quantity}</TableCell>
                                                    <TableCell className="text-right tabular-nums">
                                                        {formatCurrency(item.total_amount)}
                                                    </TableCell>
                                                </TableRow>
                                            ))}
                                    </TableBody>
                                </Table>
                            </div>
                        </div>

                        <div>
                            <h3 className="mb-2 text-sm font-medium">Payments</h3>
                            {booking.folio.payments.length === 0 ? (
                                <p className="text-sm text-muted-foreground">No payments recorded yet.</p>
                            ) : (
                                <div className="overflow-hidden rounded-md border">
                                    <Table>
                                        <TableHeader>
                                            <TableRow>
                                                <TableHead>Receipt</TableHead>
                                                <TableHead>Method</TableHead>
                                                <TableHead>Type</TableHead>
                                                <TableHead className="text-right">Amount</TableHead>
                                            </TableRow>
                                        </TableHeader>
                                        <TableBody>
                                            {booking.folio.payments.map((p) => (
                                                <TableRow key={p.id}>
                                                    <TableCell className="font-medium">{p.receipt_number}</TableCell>
                                                    <TableCell>{humanizeEnum(p.method)}</TableCell>
                                                    <TableCell>{humanizeEnum(p.payment_type)}</TableCell>
                                                    <TableCell className="text-right tabular-nums">
                                                        {formatCurrency(p.amount)}
                                                    </TableCell>
                                                </TableRow>
                                            ))}
                                        </TableBody>
                                    </Table>
                                </div>
                            )}
                        </div>

                        <Separator />
                        <div className="ml-auto max-w-xs space-y-1.5 text-sm">
                            <div className="flex justify-between">
                                <span className="text-muted-foreground">Gross Folio Charges</span>
                                <span className="tabular-nums">{formatCurrency(booking.folio.gross_total)}</span>
                            </div>
                            <div className="flex justify-between">
                                <span className="text-muted-foreground">Net Payments</span>
                                <span className="tabular-nums">{formatCurrency(booking.folio.net_paid)}</span>
                            </div>
                            <Separator />
                            <div className="flex justify-between text-base font-semibold">
                                <span>Balance Due</span>
                                <span className="tabular-nums">{formatCurrency(booking.folio.balance_due)}</span>
                            </div>
                        </div>
                    </CardContent>
                </Card>
            </div>
        </PublicLayout>
    );
}
