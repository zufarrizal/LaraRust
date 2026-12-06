import { Form, Head, usePage } from '@inertiajs/react';
import { AlertTriangleIcon, CheckCircle2Icon, MoonStarIcon } from 'lucide-react';
import { useState } from 'react';

import { DataTable, type HotelColumnDef } from '@/components/data-table';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { AdminLayout } from '@/layouts/AdminLayout';
import { type DashboardMetrics, type SharedProps, formatCurrency } from '@/types/hotel';

interface NightAuditRow {
    id: number;
    audit_date: string;
    rooms_available: number;
    rooms_occupied: number;
    occupancy_rate: string;
    adr: string;
    revpar: string;
    room_revenue: string;
    extra_revenue: string;
    total_payments_collected: string;
    unsettled_departures_count: number;
    closed_by_name: string | null;
}

interface NightAuditProps {
    today: string;
    alreadyClosedToday: boolean;
    unsettledDepartures: number;
    metrics: DashboardMetrics;
    audits: NightAuditRow[];
}

export default function NightAuditIndex({
    today,
    alreadyClosedToday,
    unsettledDepartures,
    metrics,
    audits,
}: NightAuditProps) {
    const isAdmin = Boolean(usePage<SharedProps>().props.auth?.user?.is_admin);
    const [confirmOpen, setConfirmOpen] = useState(false);

    const columns: HotelColumnDef<NightAuditRow>[] = [
        { accessorKey: 'audit_date', header: 'Business Date' },
        {
            accessorKey: 'occupancy_rate',
            header: 'Occupancy',
            cell: ({ row }) => (
                <span className="tabular-nums">
                    {row.original.occupancy_rate}% ({row.original.rooms_occupied}/{row.original.rooms_available})
                </span>
            ),
        },
        {
            accessorKey: 'adr',
            header: 'ADR',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.adr)}</span>,
        },
        {
            accessorKey: 'revpar',
            header: 'RevPAR',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.revpar)}</span>,
        },
        {
            accessorKey: 'room_revenue',
            header: 'Room Revenue',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.room_revenue)}</span>,
        },
        {
            accessorKey: 'extra_revenue',
            header: 'Extras',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.extra_revenue)}</span>,
        },
        {
            accessorKey: 'closed_by_name',
            header: 'Closed By',
            cell: ({ row }) => row.original.closed_by_name ?? 'System',
        },
    ];

    return (
        <AdminLayout
            title="Night Audit & Financial Close"
            actions={
                isAdmin ? (
                    <Button type="button" size="sm" disabled={alreadyClosedToday} onClick={() => setConfirmOpen(true)}>
                        <MoonStarIcon className="mr-1.5 size-4" />
                        {alreadyClosedToday ? `Closed for ${today}` : 'Run Night Audit'}
                    </Button>
                ) : undefined
            }
        >
            <Head title="Night Audit · The Aurelia Grand Hotel" />
            <div className="space-y-6 px-4 lg:px-6">
                <Card>
                    <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-4">
                        <div>
                            <CardTitle>Business Date: {today}</CardTitle>
                            <CardDescription>
                                Pre-audit checklist and live property metrics prior to daily close.
                            </CardDescription>
                        </div>
                        {alreadyClosedToday ? (
                            <Badge variant="outline" className="gap-1.5 text-emerald-600">
                                <CheckCircle2Icon className="size-3.5" />
                                Audit Closed
                            </Badge>
                        ) : unsettledDepartures > 0 ? (
                            <Badge variant="outline" className="gap-1.5 text-amber-600">
                                <AlertTriangleIcon className="size-3.5" />
                                {unsettledDepartures} Unsettled Departure(s)
                            </Badge>
                        ) : (
                            <Badge variant="outline">Ready to Close</Badge>
                        )}
                    </CardHeader>
                    <CardContent className="grid grid-cols-2 gap-4 text-sm sm:grid-cols-4">
                        <div>
                            <div className="text-xs text-muted-foreground">Live Occupancy</div>
                            <div className="text-lg font-semibold tabular-nums">{metrics.occupancy_rate}%</div>
                        </div>
                        <div>
                            <div className="text-xs text-muted-foreground">ADR</div>
                            <div className="text-lg font-semibold tabular-nums">{formatCurrency(metrics.adr)}</div>
                        </div>
                        <div>
                            <div className="text-xs text-muted-foreground">RevPAR</div>
                            <div className="text-lg font-semibold tabular-nums">{formatCurrency(metrics.revpar)}</div>
                        </div>
                        <div>
                            <div className="text-xs text-muted-foreground">Room Run Rate</div>
                            <div className="text-lg font-semibold tabular-nums">
                                {formatCurrency(metrics.todays_revenue)}
                            </div>
                        </div>
                    </CardContent>
                </Card>

                <DataTable columns={columns} data={audits} searchPlaceholder="Search audit date or manager..." />
            </div>

            <Dialog open={confirmOpen} onOpenChange={setConfirmOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Close Business Date {today}?</DialogTitle>
                        <DialogDescription>
                            This writes an immutable daily financial &amp; occupancy snapshot. Unsettled departures:{' '}
                            {unsettledDepartures}.
                        </DialogDescription>
                    </DialogHeader>
                    <Form action="/admin/night-audit" method="post" onSuccess={() => setConfirmOpen(false)}>
                        {({ errors, processing }) => (
                            <div className="space-y-3">
                                <input type="hidden" name="audit_date" value={today} />
                                {errors.audit_date && <p className="text-xs text-destructive">{errors.audit_date}</p>}
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setConfirmOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Closing...' : 'Confirm Night Audit'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>
        </AdminLayout>
    );
}
