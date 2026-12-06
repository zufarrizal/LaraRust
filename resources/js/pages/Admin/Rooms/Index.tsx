import { Form, Head, usePage } from '@inertiajs/react';
import { PencilIcon, PlusIcon } from 'lucide-react';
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import {
    type RatePlan,
    type RoomType,
    type ServiceItem,
    type SharedProps,
    formatCurrency,
    humanizeEnum,
    statusBadgeClass,
} from '@/types/hotel';

interface RoomRow {
    id: number;
    room_type_id: number;
    room_type_name: string;
    room_type_code: string;
    base_rate: string;
    room_number: string;
    floor: number;
    status: string;
    housekeeping_notes: string | null;
    is_active: boolean;
}

interface RoomsIndexProps {
    roomTypes: RoomType[];
    rooms: RoomRow[];
    ratePlans: RatePlan[];
    serviceItems: ServiceItem[];
}

export default function RoomsIndex({ roomTypes, rooms, ratePlans, serviceItems }: RoomsIndexProps) {
    const isAdmin = Boolean(usePage<SharedProps>().props.auth?.user?.is_admin);

    const [roomModal, setRoomModal] = useState<'create' | RoomRow | null>(null);
    const [roomTypeModal, setRoomTypeModal] = useState<'create' | RoomType | null>(null);
    const [rateModal, setRateModal] = useState<'create' | RatePlan | null>(null);
    const [serviceModal, setServiceModal] = useState<'create' | ServiceItem | null>(null);

    const [rtSelect, setRtSelect] = useState(roomTypes[0] ? String(roomTypes[0].id) : '');
    const [ruleType, setRuleType] = useState<string>('promo');
    const [adjType, setAdjType] = useState<string>('percentage');
    const [svcCategory, setSvcCategory] = useState<string>('fnb');

    const roomColumns: HotelColumnDef<RoomRow>[] = [
        { accessorKey: 'room_number', header: 'Room #' },
        { accessorKey: 'floor', header: 'Floor' },
        { accessorKey: 'room_type_name', header: 'Category' },
        {
            accessorKey: 'base_rate',
            header: 'Base Rate',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.base_rate)}</span>,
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
            id: 'actions',
            header: '',
            cell: ({ row }) =>
                isAdmin ? (
                    <div className="flex justify-end">
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                                setRtSelect(String(row.original.room_type_id));
                                setRoomModal(row.original);
                            }}
                        >
                            <PencilIcon className="mr-1.5 size-3.5" />
                            Edit
                        </Button>
                    </div>
                ) : null,
        },
    ];

    const typeColumns: HotelColumnDef<RoomType>[] = [
        { accessorKey: 'code', header: 'Code' },
        { accessorKey: 'name', header: 'Category Name' },
        { accessorKey: 'bed_configuration', header: 'Bedding' },
        {
            accessorKey: 'max_adults',
            header: 'Capacity',
            cell: ({ row }) => (
                <span>
                    {row.original.max_adults}A / {row.original.max_children}C
                </span>
            ),
        },
        {
            accessorKey: 'base_rate',
            header: 'Base Rate',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.base_rate)}</span>,
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) =>
                isAdmin ? (
                    <div className="flex justify-end">
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => setRoomTypeModal(row.original)}
                        >
                            <PencilIcon className="mr-1.5 size-3.5" />
                            Edit
                        </Button>
                    </div>
                ) : null,
        },
    ];

    const rateColumns: HotelColumnDef<RatePlan>[] = [
        { accessorKey: 'name', header: 'Rule Name' },
        {
            accessorKey: 'rule_type',
            header: 'Type',
            cell: ({ row }) => <Badge variant="outline">{humanizeEnum(row.original.rule_type)}</Badge>,
        },
        {
            accessorKey: 'promo_code',
            header: 'Promo Code',
            cell: ({ row }) => row.original.promo_code ?? '—',
        },
        {
            accessorKey: 'adjustment_value',
            header: 'Adjustment',
            cell: ({ row }) =>
                row.original.adjustment_type === 'percentage'
                    ? `${row.original.adjustment_value}%`
                    : formatCurrency(row.original.adjustment_value),
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) =>
                isAdmin ? (
                    <div className="flex justify-end">
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                                setRuleType(row.original.rule_type);
                                setAdjType(row.original.adjustment_type);
                                setRateModal(row.original);
                            }}
                        >
                            <PencilIcon className="mr-1.5 size-3.5" />
                            Edit
                        </Button>
                    </div>
                ) : null,
        },
    ];

    const serviceColumns: HotelColumnDef<ServiceItem>[] = [
        { accessorKey: 'code', header: 'Code' },
        { accessorKey: 'name', header: 'Service Item' },
        {
            accessorKey: 'category',
            header: 'Category',
            cell: ({ row }) => <Badge variant="outline">{humanizeEnum(row.original.category)}</Badge>,
        },
        {
            accessorKey: 'unit_price',
            header: 'Price',
            cell: ({ row }) => <span className="tabular-nums">{formatCurrency(row.original.unit_price)}</span>,
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) =>
                isAdmin ? (
                    <div className="flex justify-end">
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                                setSvcCategory(row.original.category);
                                setServiceModal(row.original);
                            }}
                        >
                            <PencilIcon className="mr-1.5 size-3.5" />
                            Edit
                        </Button>
                    </div>
                ) : null,
        },
    ];

    return (
        <AdminLayout title="Rooms, Categories & Pricing">
            <Head title="Rooms & Rates · The Aurelia Grand Hotel" />
            <div className="px-4 lg:px-6">
                <Tabs defaultValue="rooms" className="space-y-4">
                    <TabsList>
                        <TabsTrigger value="rooms">Physical Rooms ({rooms.length})</TabsTrigger>
                        <TabsTrigger value="types">Room Categories ({roomTypes.length})</TabsTrigger>
                        <TabsTrigger value="rates">Rate Plans ({ratePlans.length})</TabsTrigger>
                        <TabsTrigger value="services">Service Catalog ({serviceItems.length})</TabsTrigger>
                    </TabsList>

                    <TabsContent value="rooms">
                        <DataTable
                            columns={roomColumns}
                            data={rooms}
                            searchPlaceholder="Search room number or category..."
                            filterColumn="status"
                            filterLabel="All Statuses"
                            filterOptions={[
                                { label: 'Available', value: 'available' },
                                { label: 'Occupied', value: 'occupied' },
                                { label: 'Dirty', value: 'dirty' },
                                { label: 'Cleaning', value: 'cleaning' },
                                { label: 'Maintenance', value: 'maintenance' },
                            ]}
                            toolbarAction={
                                isAdmin ? (
                                    <Button
                                        type="button"
                                        size="sm"
                                        onClick={() => {
                                            setRtSelect(roomTypes[0] ? String(roomTypes[0].id) : '');
                                            setRoomModal('create');
                                        }}
                                    >
                                        <PlusIcon className="mr-1.5 size-4" />
                                        Add Room
                                    </Button>
                                ) : undefined
                            }
                        />
                    </TabsContent>

                    <TabsContent value="types">
                        <DataTable
                            columns={typeColumns}
                            data={roomTypes}
                            searchPlaceholder="Search room categories..."
                            toolbarAction={
                                isAdmin ? (
                                    <Button type="button" size="sm" onClick={() => setRoomTypeModal('create')}>
                                        <PlusIcon className="mr-1.5 size-4" />
                                        Add Category
                                    </Button>
                                ) : undefined
                            }
                        />
                    </TabsContent>

                    <TabsContent value="rates">
                        <DataTable
                            columns={rateColumns}
                            data={ratePlans}
                            searchPlaceholder="Search rate plans or promo codes..."
                            toolbarAction={
                                isAdmin ? (
                                    <Button
                                        type="button"
                                        size="sm"
                                        onClick={() => {
                                            setRuleType('promo');
                                            setAdjType('percentage');
                                            setRateModal('create');
                                        }}
                                    >
                                        <PlusIcon className="mr-1.5 size-4" />
                                        Add Rate Plan
                                    </Button>
                                ) : undefined
                            }
                        />
                    </TabsContent>

                    <TabsContent value="services">
                        <DataTable
                            columns={serviceColumns}
                            data={serviceItems}
                            searchPlaceholder="Search service items..."
                            toolbarAction={
                                isAdmin ? (
                                    <Button
                                        type="button"
                                        size="sm"
                                        onClick={() => {
                                            setSvcCategory('fnb');
                                            setServiceModal('create');
                                        }}
                                    >
                                        <PlusIcon className="mr-1.5 size-4" />
                                        Add Service Item
                                    </Button>
                                ) : undefined
                            }
                        />
                    </TabsContent>
                </Tabs>
            </div>

            {/* Room Create / Edit Modal */}
            <Dialog open={roomModal !== null} onOpenChange={(open) => !open && setRoomModal(null)}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{roomModal === 'create' ? 'Add Physical Room' : 'Edit Room'}</DialogTitle>
                        <DialogDescription>Assign room number, floor, and category.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={roomModal === 'create' ? '/admin/rooms' : `/admin/rooms/${roomModal?.id}`}
                        method={roomModal === 'create' ? 'post' : 'put'}
                        onSuccess={() => setRoomModal(null)}
                    >
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="flex flex-col gap-1.5">
                                    <Label>Room Category</Label>
                                    <input type="hidden" name="room_type_id" value={rtSelect} />
                                    <Select value={rtSelect} onValueChange={setRtSelect}>
                                        <SelectTrigger>
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {roomTypes.map((rt) => (
                                                <SelectItem key={rt.id} value={String(rt.id)}>
                                                    {rt.name} ({rt.code})
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                </div>
                                <div className="grid grid-cols-2 gap-3">
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="room-num">Room Number</Label>
                                        <Input
                                            id="room-num"
                                            name="room_number"
                                            defaultValue={roomModal !== 'create' ? roomModal?.room_number : ''}
                                            required
                                        />
                                        {errors.room_number && (
                                            <p className="text-xs text-destructive">{errors.room_number}</p>
                                        )}
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="room-floor">Floor</Label>
                                        <Input
                                            id="room-floor"
                                            name="floor"
                                            type="number"
                                            defaultValue={roomModal !== 'create' ? roomModal?.floor : 2}
                                            required
                                        />
                                    </div>
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setRoomModal(null)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Saving...' : 'Save Room'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Room Type Create / Edit Modal */}
            <Dialog open={roomTypeModal !== null} onOpenChange={(open) => !open && setRoomTypeModal(null)}>
                <DialogContent className="max-w-lg">
                    <DialogHeader>
                        <DialogTitle>
                            {roomTypeModal === 'create' ? 'New Room Category' : `Edit ${roomTypeModal?.name}`}
                        </DialogTitle>
                        <DialogDescription>Configure base nightly pricing, occupancy, and amenities.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={
                            roomTypeModal === 'create' ? '/admin/room-types' : `/admin/room-types/${roomTypeModal?.id}`
                        }
                        method={roomTypeModal === 'create' ? 'post' : 'put'}
                        onSuccess={() => setRoomTypeModal(null)}
                    >
                        {({ errors, processing }) => (
                            <div className="grid grid-cols-2 gap-3">
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rt-code">Code</Label>
                                    <Input
                                        id="rt-code"
                                        name="code"
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.code : ''}
                                        required
                                    />
                                    {errors.code && <p className="text-xs text-destructive">{errors.code}</p>}
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rt-rate">Base Rate ($)</Label>
                                    <Input
                                        id="rt-rate"
                                        name="base_rate"
                                        type="number"
                                        step="0.01"
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.base_rate : '180.00'}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5 col-span-2">
                                    <Label htmlFor="rt-name">Category Name</Label>
                                    <Input
                                        id="rt-name"
                                        name="name"
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.name : ''}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rt-bed">Bed Configuration</Label>
                                    <Input
                                        id="rt-bed"
                                        name="bed_configuration"
                                        defaultValue={
                                            roomTypeModal !== 'create' ? roomTypeModal?.bed_configuration : '1 King Bed'
                                        }
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rt-area">Area (m²)</Label>
                                    <Input
                                        id="rt-area"
                                        name="area_sqm"
                                        type="number"
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.area_sqm : 36}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rt-adults">Max Adults</Label>
                                    <Input
                                        id="rt-adults"
                                        name="max_adults"
                                        type="number"
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.max_adults : 2}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rt-children">Max Children</Label>
                                    <Input
                                        id="rt-children"
                                        name="max_children"
                                        type="number"
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.max_children : 1}
                                        required
                                    />
                                </div>
                                <div className="col-span-2 flex flex-col gap-1.5">
                                    <Label htmlFor="rt-amenities">Amenities (comma-separated)</Label>
                                    <Input
                                        id="rt-amenities"
                                        name="amenities"
                                        defaultValue={
                                            roomTypeModal !== 'create'
                                                ? roomTypeModal?.amenities.join(', ')
                                                : 'High-Speed Wi-Fi, Rain Shower, Espresso Bar'
                                        }
                                    />
                                </div>
                                <div className="col-span-2 flex flex-col gap-1.5">
                                    <Label htmlFor="rt-desc">Description</Label>
                                    <Textarea
                                        id="rt-desc"
                                        name="description"
                                        rows={2}
                                        defaultValue={roomTypeModal !== 'create' ? roomTypeModal?.description : ''}
                                        required
                                    />
                                </div>
                                <DialogFooter className="col-span-2 pt-2">
                                    <Button type="button" variant="outline" onClick={() => setRoomTypeModal(null)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Saving...' : 'Save Category'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Rate Plan Create / Edit Modal */}
            <Dialog open={rateModal !== null} onOpenChange={(open) => !open && setRateModal(null)}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{rateModal === 'create' ? 'New Rate Plan' : 'Edit Rate Plan'}</DialogTitle>
                        <DialogDescription>Manage seasonal, weekend, or promo code pricing rules.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={rateModal === 'create' ? '/admin/rate-plans' : `/admin/rate-plans/${rateModal?.id}`}
                        method={rateModal === 'create' ? 'post' : 'put'}
                        onSuccess={() => setRateModal(null)}
                    >
                        {({ processing }) => (
                            <div className="space-y-4">
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="rp-name">Rule Name</Label>
                                    <Input
                                        id="rp-name"
                                        name="name"
                                        defaultValue={rateModal !== 'create' ? rateModal?.name : ''}
                                        required
                                    />
                                </div>
                                <div className="grid grid-cols-2 gap-3">
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Rule Type</Label>
                                        <input type="hidden" name="rule_type" value={ruleType} />
                                        <Select value={ruleType} onValueChange={setRuleType}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="promo">Promo Code</SelectItem>
                                                <SelectItem value="seasonal">Seasonal</SelectItem>
                                                <SelectItem value="weekend">Weekend</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="rp-promo">Promo Code</Label>
                                        <Input
                                            id="rp-promo"
                                            name="promo_code"
                                            defaultValue={rateModal !== 'create' ? (rateModal?.promo_code ?? '') : ''}
                                            placeholder="CORP20"
                                        />
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Adjustment Type</Label>
                                        <input type="hidden" name="adjustment_type" value={adjType} />
                                        <Select value={adjType} onValueChange={setAdjType}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="percentage">Percentage (%)</SelectItem>
                                                <SelectItem value="fixed">Fixed ($)</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="rp-val">Value</Label>
                                        <Input
                                            id="rp-val"
                                            name="adjustment_value"
                                            type="number"
                                            step="0.01"
                                            defaultValue={
                                                rateModal !== 'create' ? rateModal?.adjustment_value : '15.00'
                                            }
                                            required
                                        />
                                    </div>
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setRateModal(null)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Saving...' : 'Save Rate Plan'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Service Catalog Create / Edit Modal */}
            <Dialog open={serviceModal !== null} onOpenChange={(open) => !open && setServiceModal(null)}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>
                            {serviceModal === 'create' ? 'New Service Item' : 'Edit Service Item'}
                        </DialogTitle>
                        <DialogDescription>Configure billable hotel services and extras.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={serviceModal === 'create' ? '/admin/services' : `/admin/services/${serviceModal?.id}`}
                        method={serviceModal === 'create' ? 'post' : 'put'}
                        onSuccess={() => setServiceModal(null)}
                    >
                        {({ processing }) => (
                            <div className="space-y-4">
                                <div className="grid grid-cols-2 gap-3">
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="svc-code">Code</Label>
                                        <Input
                                            id="svc-code"
                                            name="code"
                                            defaultValue={serviceModal !== 'create' ? serviceModal?.code : ''}
                                            required
                                        />
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="svc-price">Unit Price ($)</Label>
                                        <Input
                                            id="svc-price"
                                            name="unit_price"
                                            type="number"
                                            step="0.01"
                                            defaultValue={
                                                serviceModal !== 'create' ? serviceModal?.unit_price : '25.00'
                                            }
                                            required
                                        />
                                    </div>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="svc-name">Service Name</Label>
                                    <Input
                                        id="svc-name"
                                        name="name"
                                        defaultValue={serviceModal !== 'create' ? serviceModal?.name : ''}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label>Category</Label>
                                    <input type="hidden" name="category" value={svcCategory} />
                                    <Select value={svcCategory} onValueChange={setSvcCategory}>
                                        <SelectTrigger>
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            <SelectItem value="fnb">Food &amp; Beverage</SelectItem>
                                            <SelectItem value="laundry">Laundry</SelectItem>
                                            <SelectItem value="transport">Transport</SelectItem>
                                            <SelectItem value="spa">Spa &amp; Wellness</SelectItem>
                                            <SelectItem value="extra_bed">Extra Bed</SelectItem>
                                            <SelectItem value="late_checkout">Late Check-Out</SelectItem>
                                        </SelectContent>
                                    </Select>
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setServiceModal(null)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Saving...' : 'Save Service'}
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
