import { Form, Head, Link, usePage } from '@inertiajs/react';
import {
    ArrowLeftIcon,
    ArrowRightLeftIcon,
    BanIcon,
    CreditCardIcon,
    LogInIcon,
    LogOutIcon,
    PlusIcon,
    PrinterIcon,
    ReceiptTextIcon,
    Trash2Icon,
} from 'lucide-react';
import { useState } from 'react';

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
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Separator } from '@/components/ui/separator';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import {
    type FolioItem,
    type FolioSummary,
    type Guest,
    type Room,
    type RoomType,
    type ServiceItem,
    type SharedProps,
    formatCurrency,
    humanizeEnum,
    statusBadgeClass,
} from '@/types/hotel';

interface ReservationShowProps {
    reservation: {
        id: number;
        booking_code: string;
        source: string;
        status: string;
        check_in_date: string;
        check_out_date: string;
        actual_checked_in_at: string | null;
        actual_checked_out_at: string | null;
        adults: number;
        children: number;
        total_amount: string;
        special_requests: string | null;
        guest: Guest;
        room_type: RoomType;
        room: Room | null;
        folio: FolioSummary;
        status_logs: {
            id: number;
            from_status: string | null;
            to_status: string;
            reason: string | null;
            changed_by_name: string | null;
            created_at: string;
        }[];
    };
    cleanRooms: Room[];
    serviceItems: ServiceItem[];
}

export default function ReservationShow({ reservation, cleanRooms, serviceItems }: ReservationShowProps) {
    const user = usePage<SharedProps>().props.auth?.user;
    const isAdmin = Boolean(user?.is_admin);

    const [checkInOpen, setCheckInOpen] = useState(false);
    const [checkOutOpen, setCheckOutOpen] = useState(false);
    const [moveRoomOpen, setMoveRoomOpen] = useState(false);
    const [cancelOpen, setCancelOpen] = useState(false);
    const [chargeOpen, setChargeOpen] = useState(false);
    const [paymentOpen, setPaymentOpen] = useState(false);
    const [voidTarget, setVoidTarget] = useState<FolioItem | null>(null);

    const matchingCleanRooms = cleanRooms.filter((r) => r.room_type_id === reservation.room_type.id);
    const [selectedRoomId, setSelectedRoomId] = useState(
        reservation.room ? String(reservation.room.id) : matchingCleanRooms[0] ? String(matchingCleanRooms[0].id) : '',
    );
    const [moveTargetRoomId, setMoveTargetRoomId] = useState(cleanRooms[0] ? String(cleanRooms[0].id) : '');

    const [chargeMode, setChargeMode] = useState<'catalog' | 'custom'>('catalog');
    const [serviceId, setServiceId] = useState(serviceItems[0] ? String(serviceItems[0].id) : '');
    const [customType, setCustomType] = useState('adjustment');

    const [paymentType, setPaymentType] = useState('settlement');
    const [paymentMethod, setPaymentMethod] = useState('credit_card');

    const balancePositive = Number.parseFloat(reservation.folio.balance_due) > 0;

    return (
        <AdminLayout
            title={`Reservation ${reservation.booking_code}`}
            actions={
                <div className="flex flex-wrap items-center gap-2">
                    <Button variant="ghost" size="sm" asChild>
                        <Link href="/admin/reservations">
                            <ArrowLeftIcon className="mr-1.5 size-4" />
                            All Reservations
                        </Link>
                    </Button>
                    <Button type="button" variant="outline" size="sm" onClick={() => window.print()}>
                        <PrinterIcon className="mr-1.5 size-4" />
                        Print Folio
                    </Button>
                    {(reservation.status === 'pending' || reservation.status === 'confirmed') && (
                        <>
                            <Button type="button" size="sm" onClick={() => setCheckInOpen(true)}>
                                <LogInIcon className="mr-1.5 size-4" />
                                Check In
                            </Button>
                            <Button type="button" variant="outline" size="sm" onClick={() => setCancelOpen(true)}>
                                <BanIcon className="mr-1.5 size-4 text-destructive" />
                                Cancel / No-Show
                            </Button>
                        </>
                    )}
                    {reservation.status === 'checked_in' && (
                        <>
                            <Button type="button" variant="outline" size="sm" onClick={() => setMoveRoomOpen(true)}>
                                <ArrowRightLeftIcon className="mr-1.5 size-4" />
                                Move Room
                            </Button>
                            <Button type="button" size="sm" onClick={() => setCheckOutOpen(true)}>
                                <LogOutIcon className="mr-1.5 size-4" />
                                Check Out
                            </Button>
                        </>
                    )}
                </div>
            }
        >
            <Head title={`${reservation.booking_code} · The Aurelia Grand Hotel`} />

            <div className="grid grid-cols-1 gap-6 px-4 lg:grid-cols-3 lg:px-6">
                {/* Summary & Guest Card */}
                <Card className="lg:col-span-2">
                    <CardHeader className="flex flex-row items-start justify-between">
                        <div>
                            <CardTitle>{reservation.guest.full_name}</CardTitle>
                            <CardDescription>
                                {reservation.guest.email} · {reservation.guest.phone} ·{' '}
                                {humanizeEnum(reservation.guest.vip_tier)} VIP
                            </CardDescription>
                        </div>
                        <Badge variant="outline" className={statusBadgeClass(reservation.status)}>
                            {humanizeEnum(reservation.status)}
                        </Badge>
                    </CardHeader>
                    <CardContent className="grid grid-cols-2 gap-4 text-sm sm:grid-cols-4">
                        <div>
                            <div className="text-xs text-muted-foreground">Room Category</div>
                            <div className="font-medium">{reservation.room_type.name}</div>
                        </div>
                        <div>
                            <div className="text-xs text-muted-foreground">Assigned Room</div>
                            <div className="font-medium">
                                {reservation.room ? `Room ${reservation.room.room_number}` : 'Unassigned'}
                            </div>
                        </div>
                        <div>
                            <div className="text-xs text-muted-foreground">Stay Dates</div>
                            <div className="font-medium tabular-nums">
                                {reservation.check_in_date} → {reservation.check_out_date}
                            </div>
                        </div>
                        <div>
                            <div className="text-xs text-muted-foreground">Occupancy / Source</div>
                            <div className="font-medium">
                                {reservation.adults}A {reservation.children}C · {humanizeEnum(reservation.source)}
                            </div>
                        </div>
                    </CardContent>
                </Card>

                {/* Financial Balance Card */}
                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2 text-base">
                            <ReceiptTextIcon className="size-4" />
                            Folio Balance
                        </CardTitle>
                        <CardDescription>Real-time ledger calculation</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-2 text-sm">
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Room Charges</span>
                            <span className="tabular-nums">{formatCurrency(reservation.folio.room_charges_total)}</span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Extras &amp; Services</span>
                            <span className="tabular-nums">{formatCurrency(reservation.folio.extras_total)}</span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Net Paid</span>
                            <span className="tabular-nums">{formatCurrency(reservation.folio.net_paid)}</span>
                        </div>
                        <Separator />
                        <div className="flex justify-between text-base font-semibold">
                            <span>Balance Due</span>
                            <span className="tabular-nums">{formatCurrency(reservation.folio.balance_due)}</span>
                        </div>
                        <div className="flex gap-2 pt-2">
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className="flex-1"
                                onClick={() => setChargeOpen(true)}
                            >
                                <PlusIcon className="mr-1.5 size-3.5" />
                                Add Charge
                            </Button>
                            <Button type="button" size="sm" className="flex-1" onClick={() => setPaymentOpen(true)}>
                                <CreditCardIcon className="mr-1.5 size-3.5" />
                                Payment
                            </Button>
                        </div>
                    </CardContent>
                </Card>

                {/* Folio Items & Payments */}
                <Card className="lg:col-span-2">
                    <CardHeader>
                        <CardTitle>Itemized Folio Charges</CardTitle>
                        <CardDescription>All room nights, extra services, adjustments, and void logs</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-6">
                        <div className="overflow-hidden rounded-md border">
                            <Table>
                                <TableHeader className="bg-muted/50">
                                    <TableRow>
                                        <TableHead>Date</TableHead>
                                        <TableHead>Description</TableHead>
                                        <TableHead className="text-right">Qty</TableHead>
                                        <TableHead className="text-right">Total</TableHead>
                                        <TableHead className="text-right"></TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {reservation.folio.items.map((item) => (
                                        <TableRow key={item.id} className={item.is_voided ? 'opacity-50' : ''}>
                                            <TableCell className="text-xs">{item.posted_date}</TableCell>
                                            <TableCell>
                                                <div className={item.is_voided ? 'line-through' : 'font-medium'}>
                                                    {item.description}
                                                </div>
                                                {item.void_reason && (
                                                    <div className="text-xs text-destructive">
                                                        Voided: {item.void_reason}
                                                    </div>
                                                )}
                                            </TableCell>
                                            <TableCell className="text-right">{item.quantity}</TableCell>
                                            <TableCell className="text-right tabular-nums">
                                                {formatCurrency(item.total_amount)}
                                            </TableCell>
                                            <TableCell className="text-right">
                                                {isAdmin && !item.is_voided && (
                                                    <Button
                                                        type="button"
                                                        variant="ghost"
                                                        size="icon"
                                                        className="size-7"
                                                        onClick={() => setVoidTarget(item)}
                                                        title="Void item (Admin)"
                                                    >
                                                        <Trash2Icon className="size-3.5 text-destructive" />
                                                    </Button>
                                                )}
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        </div>

                        <div>
                            <h4 className="mb-2 text-sm font-medium">Payment Ledger</h4>
                            {reservation.folio.payments.length === 0 ? (
                                <p className="text-sm text-muted-foreground">No payments collected yet.</p>
                            ) : (
                                <div className="overflow-hidden rounded-md border">
                                    <Table>
                                        <TableHeader className="bg-muted/50">
                                            <TableRow>
                                                <TableHead>Receipt</TableHead>
                                                <TableHead>Type</TableHead>
                                                <TableHead>Method</TableHead>
                                                <TableHead>Ref</TableHead>
                                                <TableHead className="text-right">Amount</TableHead>
                                            </TableRow>
                                        </TableHeader>
                                        <TableBody>
                                            {reservation.folio.payments.map((p) => (
                                                <TableRow key={p.id}>
                                                    <TableCell className="font-medium">{p.receipt_number}</TableCell>
                                                    <TableCell>{humanizeEnum(p.payment_type)}</TableCell>
                                                    <TableCell>{humanizeEnum(p.method)}</TableCell>
                                                    <TableCell className="text-xs text-muted-foreground">
                                                        {p.reference_number ?? '—'}
                                                    </TableCell>
                                                    <TableCell className="text-right tabular-nums">
                                                        {p.payment_type === 'refund' ? '-' : ''}
                                                        {formatCurrency(p.amount)}
                                                    </TableCell>
                                                </TableRow>
                                            ))}
                                        </TableBody>
                                    </Table>
                                </div>
                            )}
                        </div>
                    </CardContent>
                </Card>

                {/* Status Audit Timeline */}
                <Card>
                    <CardHeader>
                        <CardTitle>Activity Timeline</CardTitle>
                        <CardDescription>Immutable front desk state history</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-3 text-sm">
                        {reservation.status_logs.map((log) => (
                            <div key={log.id} className="rounded-md border p-3">
                                <div className="flex items-center justify-between font-medium">
                                    <span>
                                        {log.from_status ? `${humanizeEnum(log.from_status)} → ` : ''}
                                        {humanizeEnum(log.to_status)}
                                    </span>
                                </div>
                                {log.reason && <p className="mt-1 text-xs text-muted-foreground">{log.reason}</p>}
                                <div className="mt-1 text-[11px] text-muted-foreground">
                                    {log.changed_by_name ?? 'Guest / System'}
                                </div>
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>

            {/* Check-In Modal */}
            <Dialog open={checkInOpen} onOpenChange={setCheckInOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Check In · {reservation.booking_code}</DialogTitle>
                        <DialogDescription>Select an available clean room to complete check-in.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={`/admin/reservations/${reservation.id}/check-in`}
                        method="post"
                        onSuccess={() => setCheckInOpen(false)}
                    >
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <input type="hidden" name="room_id" value={selectedRoomId} />
                                <Select value={selectedRoomId} onValueChange={setSelectedRoomId}>
                                    <SelectTrigger>
                                        <SelectValue placeholder="Choose clean room" />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {matchingCleanRooms.map((r) => (
                                            <SelectItem key={r.id} value={String(r.id)}>
                                                Room {r.room_number} (Floor {r.floor})
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                                {errors.room_id && <p className="text-xs text-destructive">{errors.room_id}</p>}
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setCheckInOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing || !selectedRoomId}>
                                        {processing ? 'Checking in...' : 'Confirm Check-In'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Move Room Modal */}
            <Dialog open={moveRoomOpen} onOpenChange={setMoveRoomOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Relocate In-House Guest</DialogTitle>
                        <DialogDescription>
                            Previous room will be marked Dirty and queued for housekeeping.
                        </DialogDescription>
                    </DialogHeader>
                    <Form
                        action={`/admin/reservations/${reservation.id}/move-room`}
                        method="post"
                        onSuccess={() => setMoveRoomOpen(false)}
                    >
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="flex flex-col gap-1.5">
                                    <Label>Destination Clean Room</Label>
                                    <input type="hidden" name="room_id" value={moveTargetRoomId} />
                                    <Select value={moveTargetRoomId} onValueChange={setMoveTargetRoomId}>
                                        <SelectTrigger>
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {cleanRooms.map((r) => (
                                                <SelectItem key={r.id} value={String(r.id)}>
                                                    Room {r.room_number} (Floor {r.floor})
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                    {errors.room_id && <p className="text-xs text-destructive">{errors.room_id}</p>}
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="move-reason">Reason</Label>
                                    <Input
                                        id="move-reason"
                                        name="reason"
                                        placeholder="Complimentary upgrade / guest request"
                                    />
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setMoveRoomOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing || !moveTargetRoomId}>
                                        Confirm Move
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Check-Out Modal */}
            <Dialog open={checkOutOpen} onOpenChange={setCheckOutOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Check Out · {reservation.booking_code}</DialogTitle>
                        <DialogDescription>
                            Balance Due: {formatCurrency(reservation.folio.balance_due)}
                        </DialogDescription>
                    </DialogHeader>
                    {balancePositive && (
                        <p className="rounded-md border border-destructive/40 bg-destructive/10 p-3 text-xs text-destructive">
                            Folio must be settled to $0.00 before check-out. Record a settlement payment first.
                        </p>
                    )}
                    <Form
                        action={`/admin/reservations/${reservation.id}/check-out`}
                        method="post"
                        onSuccess={() => setCheckOutOpen(false)}
                    >
                        {({ errors, processing }) => (
                            <div className="space-y-3">
                                {errors.balance_due && <p className="text-xs text-destructive">{errors.balance_due}</p>}
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setCheckOutOpen(false)}>
                                        Close
                                    </Button>
                                    <Button type="submit" disabled={processing || balancePositive}>
                                        {processing ? 'Checking out...' : 'Complete Check-Out'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Cancel / No-Show Modal */}
            <Dialog open={cancelOpen} onOpenChange={setCancelOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Cancel or Mark No-Show</DialogTitle>
                        <DialogDescription>Release inventory for {reservation.booking_code}.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={`/admin/reservations/${reservation.id}/cancel`}
                        method="post"
                        onSuccess={() => setCancelOpen(false)}
                    >
                        {({ processing }) => (
                            <div className="space-y-4">
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="cancel-reason">Reason</Label>
                                    <Textarea
                                        id="cancel-reason"
                                        name="reason"
                                        rows={2}
                                        placeholder="Guest requested cancellation"
                                    />
                                </div>
                                <DialogFooter className="gap-2">
                                    <Button type="button" variant="outline" onClick={() => setCancelOpen(false)}>
                                        Keep Active
                                    </Button>
                                    <Button
                                        type="submit"
                                        formAction={`/admin/reservations/${reservation.id}/no-show`}
                                        variant="secondary"
                                        disabled={processing}
                                    >
                                        Mark No-Show
                                    </Button>
                                    <Button type="submit" variant="destructive" disabled={processing}>
                                        Cancel Booking
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Add Charge Modal */}
            <Dialog open={chargeOpen} onOpenChange={setChargeOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Post Folio Charge</DialogTitle>
                        <DialogDescription>Add a service catalog item or custom adjustment.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={`/admin/reservations/${reservation.id}/charges`}
                        method="post"
                        onSuccess={() => setChargeOpen(false)}
                    >
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="flex gap-2">
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant={chargeMode === 'catalog' ? 'default' : 'outline'}
                                        onClick={() => setChargeMode('catalog')}
                                    >
                                        Service Catalog
                                    </Button>
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant={chargeMode === 'custom' ? 'default' : 'outline'}
                                        onClick={() => setChargeMode('custom')}
                                    >
                                        Custom Adjustment
                                    </Button>
                                </div>

                                {chargeMode === 'catalog' ? (
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Service Item</Label>
                                        <input type="hidden" name="service_item_id" value={serviceId} />
                                        <Select value={serviceId} onValueChange={setServiceId}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {serviceItems.map((svc) => (
                                                    <SelectItem key={svc.id} value={String(svc.id)}>
                                                        {svc.name} ({formatCurrency(svc.unit_price)})
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                    </div>
                                ) : (
                                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                        <div className="flex flex-col gap-1.5">
                                            <Label>Item Type</Label>
                                            <input type="hidden" name="item_type" value={customType} />
                                            <Select value={customType} onValueChange={setCustomType}>
                                                <SelectTrigger>
                                                    <SelectValue />
                                                </SelectTrigger>
                                                <SelectContent>
                                                    <SelectItem value="adjustment">Adjustment</SelectItem>
                                                    <SelectItem value="extra_service">Extra Service</SelectItem>
                                                    <SelectItem value="discount">Discount</SelectItem>
                                                </SelectContent>
                                            </Select>
                                        </div>
                                        <div className="flex flex-col gap-1.5">
                                            <Label htmlFor="custom-unit-price">Unit Price ($)</Label>
                                            <Input
                                                id="custom-unit-price"
                                                name="unit_price"
                                                type="number"
                                                step="0.01"
                                                required
                                            />
                                            {errors.unit_price && (
                                                <p className="text-xs text-destructive">{errors.unit_price}</p>
                                            )}
                                        </div>
                                        <div className="flex flex-col gap-1.5 sm:col-span-2">
                                            <Label htmlFor="custom-desc">Description</Label>
                                            <Input id="custom-desc" name="description" required />
                                            {errors.description && (
                                                <p className="text-xs text-destructive">{errors.description}</p>
                                            )}
                                        </div>
                                    </div>
                                )}

                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="charge-qty">Quantity</Label>
                                    <Input
                                        id="charge-qty"
                                        name="quantity"
                                        type="number"
                                        min={1}
                                        defaultValue={1}
                                        required
                                    />
                                </div>

                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setChargeOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Posting...' : 'Post Charge'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Record Payment Modal */}
            <Dialog open={paymentOpen} onOpenChange={setPaymentOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Record Payment / Refund</DialogTitle>
                        <DialogDescription>
                            Current balance due: {formatCurrency(reservation.folio.balance_due)}
                        </DialogDescription>
                    </DialogHeader>
                    <Form
                        action={`/admin/reservations/${reservation.id}/payments`}
                        method="post"
                        onSuccess={() => setPaymentOpen(false)}
                    >
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="grid grid-cols-2 gap-3">
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Transaction Type</Label>
                                        <input type="hidden" name="payment_type" value={paymentType} />
                                        <Select value={paymentType} onValueChange={setPaymentType}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="settlement">Settlement</SelectItem>
                                                <SelectItem value="deposit">Deposit</SelectItem>
                                                {isAdmin && <SelectItem value="refund">Refund</SelectItem>}
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Method</Label>
                                        <input type="hidden" name="method" value={paymentMethod} />
                                        <Select value={paymentMethod} onValueChange={setPaymentMethod}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="credit_card">Credit Card</SelectItem>
                                                <SelectItem value="debit_card">Debit Card</SelectItem>
                                                <SelectItem value="qris">QRIS</SelectItem>
                                                <SelectItem value="bank_transfer">Bank Transfer</SelectItem>
                                                <SelectItem value="cash">Cash</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="pay-amount">Amount ($)</Label>
                                    <Input
                                        id="pay-amount"
                                        name="amount"
                                        type="number"
                                        step="0.01"
                                        min="0.01"
                                        defaultValue={balancePositive ? reservation.folio.balance_due : '0.00'}
                                        required
                                    />
                                    {errors.amount && <p className="text-xs text-destructive">{errors.amount}</p>}
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="pay-ref">Reference / Auth Code</Label>
                                    <Input id="pay-ref" name="reference_number" placeholder="EDC-4491 / QRIS-8820" />
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setPaymentOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Saving...' : 'Record Payment'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Admin Void Item Modal */}
            <Dialog open={voidTarget !== null} onOpenChange={(open) => !open && setVoidTarget(null)}>
                <DialogContent>
                    {voidTarget && (
                        <>
                            <DialogHeader>
                                <DialogTitle>Void Folio Charge</DialogTitle>
                                <DialogDescription>
                                    {voidTarget.description} ({formatCurrency(voidTarget.total_amount)})
                                </DialogDescription>
                            </DialogHeader>
                            <Form
                                action={`/admin/folio-items/${voidTarget.id}/void`}
                                method="post"
                                onSuccess={() => setVoidTarget(null)}
                            >
                                {({ errors, processing }) => (
                                    <div className="space-y-4">
                                        <div className="flex flex-col gap-1.5">
                                            <Label htmlFor="void-reason">Mandatory Audit Reason</Label>
                                            <Input
                                                id="void-reason"
                                                name="void_reason"
                                                required
                                                placeholder="Courtesy waiver / duplicate charge"
                                            />
                                            {errors.void_reason && (
                                                <p className="text-xs text-destructive">{errors.void_reason}</p>
                                            )}
                                        </div>
                                        <DialogFooter>
                                            <Button type="button" variant="outline" onClick={() => setVoidTarget(null)}>
                                                Cancel
                                            </Button>
                                            <Button type="submit" variant="destructive" disabled={processing}>
                                                {processing ? 'Voiding...' : 'Confirm Void'}
                                            </Button>
                                        </DialogFooter>
                                    </div>
                                )}
                            </Form>
                        </>
                    )}
                </DialogContent>
            </Dialog>
        </AdminLayout>
    );
}
