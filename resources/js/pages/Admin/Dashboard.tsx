import { Form, Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowRightIcon, CheckCircle2Icon, LogInIcon, LogOutIcon, SparklesIcon } from 'lucide-react';
import { useState } from 'react';

import { ChartAreaInteractive } from '@/components/chart-area-interactive';
import { SectionCards } from '@/components/section-cards';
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
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { AdminLayout } from '@/layouts/AdminLayout';
import {
    type AuditTrendPoint,
    type DashboardMetrics,
    type Room,
    type SharedProps,
    formatCurrency,
    humanizeEnum,
    statusBadgeClass,
} from '@/types/hotel';

interface QueueReservation {
    id: number;
    booking_code: string;
    status: string;
    check_in_date: string;
    check_out_date: string;
    guest_name: string;
    guest_vip: string;
    room_type_id: number;
    room_type_name: string;
    room_id: number | null;
    room_number: string | null;
    balance_due: string;
}

interface QueueHousekeeping {
    id: number;
    room_number: string;
    room_type_name: string;
    task_type: string;
    priority: string;
    status: string;
    assignee_name: string | null;
}

interface DashboardProps {
    metrics: DashboardMetrics;
    trend: AuditTrendPoint[];
    arrivals: QueueReservation[];
    departures: QueueReservation[];
    inHouse: QueueReservation[];
    cleanRooms: Room[];
    housekeepingQueue: QueueHousekeeping[];
}

export default function Dashboard({
    metrics,
    trend,
    arrivals,
    departures,
    inHouse,
    cleanRooms,
    housekeepingQueue,
}: DashboardProps) {
    const user = usePage<SharedProps>().props.auth?.user;
    const canFrontDesk = Boolean(user?.can_manage_front_desk);

    const [checkInTarget, setCheckInTarget] = useState<QueueReservation | null>(null);
    const [selectedRoomId, setSelectedRoomId] = useState<string>('');
    const [checkOutTarget, setCheckOutTarget] = useState<QueueReservation | null>(null);

    function openCheckIn(res: QueueReservation) {
        setCheckInTarget(res);
        const matchingClean = cleanRooms.filter((r) => r.room_type_id === res.room_type_id);
        setSelectedRoomId(res.room_id ? String(res.room_id) : matchingClean[0] ? String(matchingClean[0].id) : '');
    }

    function renderQueueTable(rows: QueueReservation[], mode: 'arrivals' | 'departures' | 'in_house') {
        if (rows.length === 0) {
            return (
                <div className="rounded-md border border-dashed py-10 text-center text-sm text-muted-foreground">
                    No reservations in this queue right now.
                </div>
            );
        }

        return (
            <div className="overflow-hidden rounded-md border">
                <Table>
                    <TableHeader className="bg-muted/50">
                        <TableRow>
                            <TableHead>Booking</TableHead>
                            <TableHead>Guest</TableHead>
                            <TableHead>Suite / Room</TableHead>
                            <TableHead>Stay</TableHead>
                            <TableHead>Balance</TableHead>
                            <TableHead className="text-right">Action</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {rows.map((row) => (
                            <TableRow key={row.id}>
                                <TableCell className="font-medium">
                                    {canFrontDesk ? (
                                        <Link
                                            href={`/admin/reservations/${row.id}`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {row.booking_code}
                                        </Link>
                                    ) : (
                                        row.booking_code
                                    )}
                                </TableCell>
                                <TableCell>
                                    <div className="font-medium">{row.guest_name}</div>
                                    <span className="text-xs text-muted-foreground">
                                        {humanizeEnum(row.guest_vip)} VIP
                                    </span>
                                </TableCell>
                                <TableCell>
                                    <div>{row.room_type_name}</div>
                                    <div className="text-xs text-muted-foreground">
                                        {row.room_number ? `Room ${row.room_number}` : 'Unassigned'}
                                    </div>
                                </TableCell>
                                <TableCell className="text-xs tabular-nums">
                                    {row.check_in_date} → {row.check_out_date}
                                </TableCell>
                                <TableCell className="tabular-nums">{formatCurrency(row.balance_due)}</TableCell>
                                <TableCell className="text-right">
                                    {canFrontDesk && mode === 'arrivals' && (
                                        <Button type="button" size="sm" onClick={() => openCheckIn(row)}>
                                            <LogInIcon className="mr-1.5 size-3.5" />
                                            Check In
                                        </Button>
                                    )}
                                    {canFrontDesk && (mode === 'departures' || mode === 'in_house') && (
                                        <div className="flex justify-end gap-1.5">
                                            <Button variant="outline" size="sm" asChild>
                                                <Link href={`/admin/reservations/${row.id}`}>Folio</Link>
                                            </Button>
                                            <Button
                                                type="button"
                                                size="sm"
                                                variant="secondary"
                                                onClick={() => setCheckOutTarget(row)}
                                            >
                                                <LogOutIcon className="mr-1.5 size-3.5" />
                                                Check Out
                                            </Button>
                                        </div>
                                    )}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
        );
    }

    return (
        <AdminLayout
            title="Operations Dashboard"
            actions={
                canFrontDesk ? (
                    <Button size="sm" asChild>
                        <Link href="/admin/reservations">
                            Front Desk
                            <ArrowRightIcon className="ml-1.5 size-4" />
                        </Link>
                    </Button>
                ) : undefined
            }
        >
            <Head title="Operations Dashboard · The Aurelia Grand Hotel" />

            <SectionCards metrics={metrics} />

            <div className="px-4 lg:px-6">
                <ChartAreaInteractive trend={trend} />
            </div>

            <div className="grid grid-cols-1 gap-6 px-4 lg:grid-cols-3 lg:px-6">
                <Card className="lg:col-span-2">
                    <CardHeader>
                        <CardTitle>Front Desk Live Queue</CardTitle>
                        <CardDescription>
                            Expected arrivals, scheduled departures, and active in-house guests.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Tabs defaultValue="arrivals">
                            <TabsList className="mb-4">
                                <TabsTrigger value="arrivals">
                                    Arrivals <Badge variant="secondary">{arrivals.length}</Badge>
                                </TabsTrigger>
                                <TabsTrigger value="departures">
                                    Departures <Badge variant="secondary">{departures.length}</Badge>
                                </TabsTrigger>
                                <TabsTrigger value="in_house">
                                    In-House <Badge variant="secondary">{inHouse.length}</Badge>
                                </TabsTrigger>
                            </TabsList>
                            <TabsContent value="arrivals">{renderQueueTable(arrivals, 'arrivals')}</TabsContent>
                            <TabsContent value="departures">{renderQueueTable(departures, 'departures')}</TabsContent>
                            <TabsContent value="in_house">{renderQueueTable(inHouse, 'in_house')}</TabsContent>
                        </Tabs>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader className="flex flex-row items-center justify-between">
                        <div>
                            <CardTitle className="flex items-center gap-2">
                                <SparklesIcon className="size-4" />
                                Housekeeping
                            </CardTitle>
                            <CardDescription>Priority room turnover tasks</CardDescription>
                        </div>
                        <Button variant="outline" size="sm" asChild>
                            <Link href="/admin/housekeeping">View All</Link>
                        </Button>
                    </CardHeader>
                    <CardContent className="space-y-3">
                        {housekeepingQueue.length === 0 ? (
                            <p className="py-8 text-center text-sm text-muted-foreground">
                                All rooms inspected and ready.
                            </p>
                        ) : (
                            housekeepingQueue.map((task) => (
                                <div
                                    key={task.id}
                                    className="flex items-center justify-between rounded-md border p-3 text-sm"
                                >
                                    <div>
                                        <div className="font-medium">
                                            Room {task.room_number} · {humanizeEnum(task.task_type)}
                                        </div>
                                        <div className="text-xs text-muted-foreground">
                                            {task.room_type_name}
                                            {task.assignee_name ? ` · ${task.assignee_name}` : ' · Unassigned'}
                                        </div>
                                    </div>
                                    <div className="flex flex-col items-end gap-1">
                                        <Badge variant="outline" className={statusBadgeClass(task.priority)}>
                                            {humanizeEnum(task.priority)}
                                        </Badge>
                                        {task.status !== 'completed' && (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.patch(
                                                        `/admin/housekeeping/${task.id}`,
                                                        { status: 'completed' },
                                                        { preserveScroll: true },
                                                    )
                                                }
                                                className="inline-flex items-center gap-1 text-xs font-medium text-emerald-600 hover:underline dark:text-emerald-400"
                                            >
                                                <CheckCircle2Icon className="size-3" />
                                                Mark Clean
                                            </button>
                                        )}
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </div>

            {/* Check-In Modal */}
            <Dialog open={checkInTarget !== null} onOpenChange={(open) => !open && setCheckInTarget(null)}>
                <DialogContent>
                    {checkInTarget && (
                        <>
                            <DialogHeader>
                                <DialogTitle>Check In · {checkInTarget.booking_code}</DialogTitle>
                                <DialogDescription>
                                    {checkInTarget.guest_name} · {checkInTarget.room_type_name}
                                </DialogDescription>
                            </DialogHeader>
                            <Form
                                action={`/admin/reservations/${checkInTarget.id}/check-in`}
                                method="post"
                                onSuccess={() => setCheckInTarget(null)}
                            >
                                {({ errors, processing }) => (
                                    <div className="space-y-4">
                                        <div className="flex flex-col gap-2">
                                            <Label>Assign Clean Room</Label>
                                            <input type="hidden" name="room_id" value={selectedRoomId} />
                                            <Select value={selectedRoomId} onValueChange={setSelectedRoomId}>
                                                <SelectTrigger>
                                                    <SelectValue placeholder="Select an available room" />
                                                </SelectTrigger>
                                                <SelectContent>
                                                    {cleanRooms
                                                        .filter((r) => r.room_type_id === checkInTarget.room_type_id)
                                                        .map((r) => (
                                                            <SelectItem key={r.id} value={String(r.id)}>
                                                                Room {r.room_number} (Floor {r.floor})
                                                            </SelectItem>
                                                        ))}
                                                </SelectContent>
                                            </Select>
                                            {errors.room_id && (
                                                <p className="text-xs text-destructive">{errors.room_id}</p>
                                            )}
                                        </div>
                                        <DialogFooter>
                                            <Button
                                                type="button"
                                                variant="outline"
                                                onClick={() => setCheckInTarget(null)}
                                            >
                                                Cancel
                                            </Button>
                                            <Button type="submit" disabled={processing || !selectedRoomId}>
                                                {processing ? 'Checking in...' : 'Confirm Check-In'}
                                            </Button>
                                        </DialogFooter>
                                    </div>
                                )}
                            </Form>
                        </>
                    )}
                </DialogContent>
            </Dialog>

            {/* Check-Out Modal */}
            <Dialog open={checkOutTarget !== null} onOpenChange={(open) => !open && setCheckOutTarget(null)}>
                <DialogContent>
                    {checkOutTarget && (
                        <>
                            <DialogHeader>
                                <DialogTitle>Check Out · {checkOutTarget.booking_code}</DialogTitle>
                                <DialogDescription>
                                    {checkOutTarget.guest_name} · Room {checkOutTarget.room_number ?? 'Unassigned'}
                                </DialogDescription>
                            </DialogHeader>
                            <div className="rounded-md border bg-muted/40 p-3 text-sm">
                                Current Folio Balance:{' '}
                                <span className="font-semibold">{formatCurrency(checkOutTarget.balance_due)}</span>
                                {Number.parseFloat(checkOutTarget.balance_due) > 0 && (
                                    <p className="mt-1 text-xs text-destructive">
                                        Folio must be settled to $0.00 before check-out. Open Folio to record payment.
                                    </p>
                                )}
                            </div>
                            <DialogFooter>
                                <Button variant="outline" asChild>
                                    <Link href={`/admin/reservations/${checkOutTarget.id}`}>Open Folio</Link>
                                </Button>
                                <Form
                                    action={`/admin/reservations/${checkOutTarget.id}/check-out`}
                                    method="post"
                                    onSuccess={() => setCheckOutTarget(null)}
                                >
                                    {({ processing }) => (
                                        <Button
                                            type="submit"
                                            disabled={processing || Number.parseFloat(checkOutTarget.balance_due) > 0}
                                        >
                                            {processing ? 'Processing...' : 'Complete Check-Out'}
                                        </Button>
                                    )}
                                </Form>
                            </DialogFooter>
                        </>
                    )}
                </DialogContent>
            </Dialog>
        </AdminLayout>
    );
}
