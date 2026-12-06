import { Head, Link, router } from '@inertiajs/react';
import { EyeIcon, XCircleIcon } from 'lucide-react';
import { useState } from 'react';

import { DataTable, type HotelColumnDef } from '@/components/data-table';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { PublicLayout } from '@/layouts/PublicLayout';
import { formatCurrency, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface GuestBookingRow {
    id: number;
    booking_code: string;
    status: string;
    check_in_date: string;
    check_out_date: string;
    adults: number;
    children: number;
    total_amount: string;
    balance_due: string;
    room_type_name: string;
    room_number: string | null;
    can_cancel: boolean;
}

export default function MyBookings({ bookings }: { bookings: GuestBookingRow[] }) {
    const [cancelTarget, setCancelTarget] = useState<GuestBookingRow | null>(null);
    const [cancelling, setCancelling] = useState(false);

    function confirmCancel() {
        if (!cancelTarget) return;
        setCancelling(true);
        router.post(
            `/my-bookings/${cancelTarget.id}/cancel`,
            {},
            {
                preserveScroll: true,
                onFinish: () => {
                    setCancelling(false);
                    setCancelTarget(null);
                },
            },
        );
    }

    const columns: HotelColumnDef<GuestBookingRow>[] = [
        {
            accessorKey: 'booking_code',
            header: 'Booking Code',
            cell: ({ row }) => (
                <Link
                    href={`/my-bookings/${row.original.id}`}
                    className="font-medium underline-offset-4 hover:underline"
                >
                    {row.original.booking_code}
                </Link>
            ),
        },
        {
            accessorKey: 'room_type_name',
            header: 'Suite',
            cell: ({ row }) => (
                <div>
                    <div className="font-medium">{row.original.room_type_name}</div>
                    {row.original.room_number && (
                        <div className="text-xs text-muted-foreground">Room {row.original.room_number}</div>
                    )}
                </div>
            ),
        },
        {
            accessorKey: 'check_in_date',
            header: 'Stay Dates',
            cell: ({ row }) => (
                <span className="text-sm tabular-nums">
                    {row.original.check_in_date} → {row.original.check_out_date}
                </span>
            ),
        },
        {
            accessorKey: 'status',
            header: 'Status',
            cell: ({ row }) => (
                <Badge variant="outline" className={statusBadgeClass(row.original.status)}>
                    {humanizeEnum(row.original.status)}
                </Badge>
            ),
        },
        {
            accessorKey: 'total_amount',
            header: 'Total',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.total_amount)}</span>,
        },
        {
            accessorKey: 'balance_due',
            header: 'Balance Due',
            cell: ({ row }) => (
                <span className="font-medium tabular-nums">{formatCurrency(row.original.balance_due)}</span>
            ),
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) => (
                <div className="flex justify-end gap-1.5">
                    <Button variant="outline" size="sm" asChild>
                        <Link href={`/my-bookings/${row.original.id}`}>
                            <EyeIcon className="mr-1.5 size-3.5" />
                            Folio
                        </Link>
                    </Button>
                    {row.original.can_cancel && (
                        <Button type="button" variant="outline" size="sm" onClick={() => setCancelTarget(row.original)}>
                            <XCircleIcon className="mr-1.5 size-3.5 text-destructive" />
                            Cancel
                        </Button>
                    )}
                </div>
            ),
        },
    ];

    return (
        <PublicLayout>
            <Head title="My Bookings · The Aurelia Grand Hotel" />
            <div className="mx-auto max-w-7xl space-y-6 px-4 py-10 sm:px-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">My Bookings</h1>
                        <p className="text-sm text-muted-foreground">
                            Review your reservations, itemized folios, and payment status.
                        </p>
                    </div>
                    <Button asChild>
                        <Link href="/">New Reservation</Link>
                    </Button>
                </div>

                <DataTable
                    columns={columns}
                    data={bookings}
                    searchPlaceholder="Search booking code or suite..."
                    filterColumn="status"
                    filterLabel="All Statuses"
                    filterOptions={[
                        { label: 'Confirmed', value: 'confirmed' },
                        { label: 'Checked In', value: 'checked_in' },
                        { label: 'Checked Out', value: 'checked_out' },
                        { label: 'Cancelled', value: 'cancelled' },
                    ]}
                    emptyMessage="You have no reservations yet."
                />
            </div>

            <Dialog open={cancelTarget !== null} onOpenChange={(open) => !open && setCancelTarget(null)}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Cancel Reservation {cancelTarget?.booking_code}?</DialogTitle>
                        <DialogDescription>
                            This action will release your reserved room inventory for {cancelTarget?.check_in_date} to{' '}
                            {cancelTarget?.check_out_date}.
                        </DialogDescription>
                    </DialogHeader>
                    <DialogFooter>
                        <Button type="button" variant="outline" onClick={() => setCancelTarget(null)}>
                            Keep Booking
                        </Button>
                        <Button type="button" variant="destructive" disabled={cancelling} onClick={confirmCancel}>
                            {cancelling ? 'Cancelling...' : 'Confirm Cancellation'}
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </PublicLayout>
    );
}
