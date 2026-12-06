import { Form, Head, Link, usePage } from '@inertiajs/react';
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
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import { type RoomStatus, type SharedProps, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface RackRoom {
    id: number;
    room_type_id: number;
    room_type_name: string;
    room_type_code: string;
    base_rate: string;
    room_number: string;
    floor: number;
    status: RoomStatus;
    housekeeping_notes: string | null;
    current_guest_name: string | null;
    current_booking_code: string | null;
    current_reservation_id: number | null;
    current_check_out: string | null;
}

export default function RoomRack({ rooms }: { rooms: RackRoom[] }) {
    const canFrontDesk = Boolean(usePage<SharedProps>().props.auth?.user?.can_manage_front_desk);
    const [selectedRoom, setSelectedRoom] = useState<RackRoom | null>(null);
    const [statusValue, setStatusValue] = useState<RoomStatus>('available');

    const floors = Array.from(new Set(rooms.map((r) => r.floor))).sort((a, b) => a - b);

    function openRoom(room: RackRoom) {
        setSelectedRoom(room);
        setStatusValue(room.status);
    }

    return (
        <AdminLayout title="Live Room Rack">
            <Head title="Room Rack · The Aurelia Grand Hotel" />
            <div className="space-y-6 px-4 lg:px-6">
                <div className="flex flex-wrap gap-2">
                    {(['available', 'occupied', 'dirty', 'cleaning', 'maintenance'] as RoomStatus[]).map((st) => (
                        <Badge key={st} variant="outline" className={statusBadgeClass(st)}>
                            {humanizeEnum(st)}: {rooms.filter((r) => r.status === st).length}
                        </Badge>
                    ))}
                </div>

                {floors.map((floor) => (
                    <Card key={floor}>
                        <CardHeader>
                            <CardTitle className="text-base">Floor {floor}</CardTitle>
                            <CardDescription>
                                Click any room tile to inspect occupancy or update status.
                            </CardDescription>
                        </CardHeader>
                        <CardContent className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-6">
                            {rooms
                                .filter((r) => r.floor === floor)
                                .map((room) => (
                                    <button
                                        key={room.id}
                                        type="button"
                                        onClick={() => openRoom(room)}
                                        className="flex flex-col items-start gap-2 rounded-lg border bg-card p-3 text-left transition hover:border-primary/50 hover:bg-accent/40"
                                    >
                                        <div className="flex w-full items-center justify-between">
                                            <span className="text-base font-semibold tabular-nums">
                                                {room.room_number}
                                            </span>
                                            <span className="text-[11px] font-medium text-muted-foreground">
                                                {room.room_type_code}
                                            </span>
                                        </div>
                                        <Badge variant="outline" className={statusBadgeClass(room.status)}>
                                            {humanizeEnum(room.status)}
                                        </Badge>
                                        <div className="w-full truncate text-xs text-muted-foreground">
                                            {room.current_guest_name ?? room.room_type_name}
                                        </div>
                                    </button>
                                ))}
                        </CardContent>
                    </Card>
                ))}
            </div>

            <Dialog open={selectedRoom !== null} onOpenChange={(open) => !open && setSelectedRoom(null)}>
                <DialogContent>
                    {selectedRoom && (
                        <>
                            <DialogHeader>
                                <DialogTitle>
                                    Room {selectedRoom.room_number} · {selectedRoom.room_type_name}
                                </DialogTitle>
                                <DialogDescription>
                                    Floor {selectedRoom.floor} · Currently {humanizeEnum(selectedRoom.status)}
                                </DialogDescription>
                            </DialogHeader>

                            {selectedRoom.current_reservation_id && (
                                <div className="rounded-md border bg-muted/40 p-3 text-sm">
                                    <div className="font-medium">In-House: {selectedRoom.current_guest_name}</div>
                                    <div className="text-xs text-muted-foreground">
                                        {selectedRoom.current_booking_code} · Departure {selectedRoom.current_check_out}
                                    </div>
                                    {canFrontDesk && (
                                        <Button variant="link" size="sm" className="mt-1 h-auto p-0" asChild>
                                            <Link href={`/admin/reservations/${selectedRoom.current_reservation_id}`}>
                                                Open Guest Folio →
                                            </Link>
                                        </Button>
                                    )}
                                </div>
                            )}

                            {selectedRoom.status !== 'occupied' && (
                                <Form
                                    action={`/admin/rooms/${selectedRoom.id}/status`}
                                    method="patch"
                                    onSuccess={() => setSelectedRoom(null)}
                                >
                                    {({ errors, processing }) => (
                                        <div className="space-y-4">
                                            <div className="flex flex-col gap-1.5">
                                                <Label>Update Room Status</Label>
                                                <input type="hidden" name="status" value={statusValue} />
                                                <Select
                                                    value={statusValue}
                                                    onValueChange={(v) => setStatusValue(v as RoomStatus)}
                                                >
                                                    <SelectTrigger>
                                                        <SelectValue />
                                                    </SelectTrigger>
                                                    <SelectContent>
                                                        <SelectItem value="available">Available (Clean)</SelectItem>
                                                        <SelectItem value="dirty">Dirty</SelectItem>
                                                        <SelectItem value="cleaning">Cleaning</SelectItem>
                                                        <SelectItem value="maintenance">Maintenance</SelectItem>
                                                    </SelectContent>
                                                </Select>
                                                {errors.status && (
                                                    <p className="text-xs text-destructive">{errors.status}</p>
                                                )}
                                            </div>
                                            <div className="flex flex-col gap-1.5">
                                                <Label htmlFor="rack-notes">Housekeeping / Engineering Notes</Label>
                                                <Textarea
                                                    id="rack-notes"
                                                    name="housekeeping_notes"
                                                    defaultValue={selectedRoom.housekeeping_notes ?? ''}
                                                    rows={2}
                                                />
                                            </div>
                                            <DialogFooter>
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    onClick={() => setSelectedRoom(null)}
                                                >
                                                    Close
                                                </Button>
                                                <Button type="submit" disabled={processing}>
                                                    {processing ? 'Updating...' : 'Save Status'}
                                                </Button>
                                            </DialogFooter>
                                        </div>
                                    )}
                                </Form>
                            )}
                        </>
                    )}
                </DialogContent>
            </Dialog>
        </AdminLayout>
    );
}
