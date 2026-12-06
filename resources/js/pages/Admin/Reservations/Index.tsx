import { Form, Head, Link } from '@inertiajs/react';
import { EyeIcon, PlusIcon } from 'lucide-react';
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
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import { type Guest, type Room, type RoomType, formatCurrency, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface ReservationRow {
    id: number;
    booking_code: string;
    source: string;
    status: string;
    check_in_date: string;
    check_out_date: string;
    adults: number;
    children: number;
    total_amount: string;
    balance_due: string;
    guest_name: string;
    guest_email: string;
    guest_vip: string;
    room_type_id: number;
    room_type_name: string;
    room_type_code: string;
    room_number: string | null;
}

interface ReservationsIndexProps {
    reservations: ReservationRow[];
    guests: Guest[];
    roomTypes: RoomType[];
    cleanRooms: Room[];
}

export default function ReservationsIndex({ reservations, guests, roomTypes, cleanRooms }: ReservationsIndexProps) {
    const initialOpen = typeof window !== 'undefined' && window.location.search.includes('new=1');
    const [createOpen, setCreateOpen] = useState(initialOpen);
    const [guestMode, setGuestMode] = useState<'existing' | 'new'>('existing');
    const [guestId, setGuestId] = useState<string>(guests[0] ? String(guests[0].id) : '');
    const [roomTypeId, setRoomTypeId] = useState<string>(roomTypes[0] ? String(roomTypes[0].id) : '');
    const [roomId, setRoomId] = useState<string>('auto');
    const [source, setSource] = useState<string>('walk_in');

    const columns: HotelColumnDef<ReservationRow>[] = [
        {
            accessorKey: 'booking_code',
            header: 'Booking',
            cell: ({ row }) => (
                <div>
                    <Link
                        href={`/admin/reservations/${row.original.id}`}
                        className="font-medium underline-offset-4 hover:underline"
                    >
                        {row.original.booking_code}
                    </Link>
                    <div className="text-xs text-muted-foreground">{humanizeEnum(row.original.source)}</div>
                </div>
            ),
        },
        {
            accessorKey: 'guest_name',
            header: 'Guest',
            cell: ({ row }) => (
                <div>
                    <div className="font-medium">{row.original.guest_name}</div>
                    <div className="text-xs text-muted-foreground">{row.original.guest_email}</div>
                </div>
            ),
        },
        {
            accessorKey: 'room_type_name',
            header: 'Suite / Room',
            cell: ({ row }) => (
                <div>
                    <div>{row.original.room_type_name}</div>
                    <div className="text-xs text-muted-foreground">
                        {row.original.room_number ? `Room ${row.original.room_number}` : 'Unassigned'}
                    </div>
                </div>
            ),
        },
        {
            accessorKey: 'check_in_date',
            header: 'Dates',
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
            header: 'Stay Total',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.total_amount)}</span>,
        },
        {
            accessorKey: 'balance_due',
            header: 'Balance',
            cell: ({ row }) => (
                <span className="font-medium tabular-nums">{formatCurrency(row.original.balance_due)}</span>
            ),
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) => (
                <div className="flex justify-end">
                    <Button variant="outline" size="sm" asChild>
                        <Link href={`/admin/reservations/${row.original.id}`}>
                            <EyeIcon className="mr-1.5 size-3.5" />
                            Manage
                        </Link>
                    </Button>
                </div>
            ),
        },
    ];

    const matchingRooms = cleanRooms.filter((r) => String(r.room_type_id) === roomTypeId);

    return (
        <AdminLayout
            title="Reservations & Front Desk"
            actions={
                <Button type="button" size="sm" onClick={() => setCreateOpen(true)}>
                    <PlusIcon className="mr-1.5 size-4" />
                    New Reservation
                </Button>
            }
        >
            <Head title="Reservations · The Aurelia Grand Hotel" />
            <div className="px-4 lg:px-6">
                <DataTable
                    columns={columns}
                    data={reservations}
                    searchPlaceholder="Search booking code, guest, room..."
                    filterColumn="status"
                    filterLabel="All Statuses"
                    filterOptions={[
                        { label: 'Pending', value: 'pending' },
                        { label: 'Confirmed', value: 'confirmed' },
                        { label: 'Checked In', value: 'checked_in' },
                        { label: 'Checked Out', value: 'checked_out' },
                        { label: 'Cancelled', value: 'cancelled' },
                        { label: 'No Show', value: 'no_show' },
                    ]}
                />
            </div>

            {/* New Walk-in / Phone Reservation Modal */}
            <Dialog open={createOpen} onOpenChange={setCreateOpen}>
                <DialogContent className="max-w-xl">
                    <DialogHeader>
                        <DialogTitle>Create Front Desk Reservation</DialogTitle>
                        <DialogDescription>
                            Book walk-in, phone, or corporate stays with live transactional inventory locking.
                        </DialogDescription>
                    </DialogHeader>
                    <Form action="/admin/reservations" method="post" onSuccess={() => setCreateOpen(false)}>
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="flex gap-2">
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant={guestMode === 'existing' ? 'default' : 'outline'}
                                        onClick={() => setGuestMode('existing')}
                                    >
                                        Existing Guest
                                    </Button>
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant={guestMode === 'new' ? 'default' : 'outline'}
                                        onClick={() => setGuestMode('new')}
                                    >
                                        New Guest Profile
                                    </Button>
                                </div>

                                {guestMode === 'existing' ? (
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Select Guest</Label>
                                        <input type="hidden" name="guest_id" value={guestId} />
                                        <Select value={guestId} onValueChange={setGuestId}>
                                            <SelectTrigger>
                                                <SelectValue placeholder="Choose a guest" />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {guests.map((g) => (
                                                    <SelectItem key={g.id} value={String(g.id)}>
                                                        {g.full_name} ({g.email})
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                    </div>
                                ) : (
                                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                        <div className="flex flex-col gap-1.5 sm:col-span-2">
                                            <Label htmlFor="new-guest-name">Guest Full Name</Label>
                                            <Input id="new-guest-name" name="guest_name" required />
                                            {errors.guest_name && (
                                                <p className="text-xs text-destructive">{errors.guest_name}</p>
                                            )}
                                        </div>
                                        <div className="flex flex-col gap-1.5">
                                            <Label htmlFor="new-guest-email">Email</Label>
                                            <Input id="new-guest-email" name="guest_email" type="email" required />
                                            {errors.guest_email && (
                                                <p className="text-xs text-destructive">{errors.guest_email}</p>
                                            )}
                                        </div>
                                        <div className="flex flex-col gap-1.5">
                                            <Label htmlFor="new-guest-phone">Phone</Label>
                                            <Input id="new-guest-phone" name="guest_phone" required />
                                        </div>
                                    </div>
                                )}

                                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Room Category</Label>
                                        <input type="hidden" name="room_type_id" value={roomTypeId} />
                                        <Select
                                            value={roomTypeId}
                                            onValueChange={(v) => {
                                                setRoomTypeId(v);
                                                setRoomId('auto');
                                            }}
                                        >
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {roomTypes.map((rt) => (
                                                    <SelectItem key={rt.id} value={String(rt.id)}>
                                                        {rt.name} ({formatCurrency(rt.base_rate)}/nt)
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                        {errors.room_type_id && (
                                            <p className="text-xs text-destructive">{errors.room_type_id}</p>
                                        )}
                                    </div>

                                    <div className="flex flex-col gap-1.5">
                                        <Label>Room Assignment</Label>
                                        {roomId !== 'auto' && <input type="hidden" name="room_id" value={roomId} />}
                                        <Select value={roomId} onValueChange={setRoomId}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="auto">Auto-assign available room</SelectItem>
                                                {matchingRooms.map((r) => (
                                                    <SelectItem key={r.id} value={String(r.id)}>
                                                        Room {r.room_number} (Floor {r.floor})
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                    </div>

                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="res-checkin">Check-In Date</Label>
                                        <Input
                                            id="res-checkin"
                                            name="check_in_date"
                                            type="date"
                                            defaultValue={new Date().toISOString().slice(0, 10)}
                                            required
                                        />
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="res-checkout">Check-Out Date</Label>
                                        <Input
                                            id="res-checkout"
                                            name="check_out_date"
                                            type="date"
                                            defaultValue={new Date(Date.now() + 86400000).toISOString().slice(0, 10)}
                                            required
                                        />
                                        {errors.check_out_date && (
                                            <p className="text-xs text-destructive">{errors.check_out_date}</p>
                                        )}
                                    </div>

                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="res-adults">Adults</Label>
                                        <Input
                                            id="res-adults"
                                            name="adults"
                                            type="number"
                                            min={1}
                                            max={6}
                                            defaultValue={2}
                                        />
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="res-children">Children</Label>
                                        <Input
                                            id="res-children"
                                            name="children"
                                            type="number"
                                            min={0}
                                            max={4}
                                            defaultValue={0}
                                        />
                                    </div>

                                    <div className="flex flex-col gap-1.5">
                                        <Label>Booking Source</Label>
                                        <input type="hidden" name="source" value={source} />
                                        <Select value={source} onValueChange={setSource}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="walk_in">Walk-In</SelectItem>
                                                <SelectItem value="phone">Phone</SelectItem>
                                                <SelectItem value="corporate">Corporate</SelectItem>
                                                <SelectItem value="website">Website</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="res-promo">Promo Code (Optional)</Label>
                                        <Input id="res-promo" name="promo_code" placeholder="CORP15" />
                                        {errors.promo_code && (
                                            <p className="text-xs text-destructive">{errors.promo_code}</p>
                                        )}
                                    </div>
                                </div>

                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="res-notes">Special Requests</Label>
                                    <Textarea id="res-notes" name="special_requests" rows={2} />
                                </div>

                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setCreateOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Creating...' : 'Create Reservation'}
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
