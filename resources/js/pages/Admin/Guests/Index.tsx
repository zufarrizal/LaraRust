import { Form, Head } from '@inertiajs/react';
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
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import { type Guest, formatCurrency, humanizeEnum } from '@/types/hotel';

interface GuestRow extends Guest {
    stays_count: number;
    lifetime_spend: string;
}

export default function GuestsIndex({ guests }: { guests: GuestRow[] }) {
    const [modalTarget, setModalTarget] = useState<'create' | GuestRow | null>(null);
    const [idType, setIdType] = useState<string>('passport');
    const [vipTier, setVipTier] = useState<string>('standard');

    function openCreate() {
        setIdType('passport');
        setVipTier('standard');
        setModalTarget('create');
    }

    function openEdit(guest: GuestRow) {
        setIdType(guest.id_type);
        setVipTier(guest.vip_tier);
        setModalTarget(guest);
    }

    const columns: HotelColumnDef<GuestRow>[] = [
        {
            accessorKey: 'full_name',
            header: 'Guest Name',
            cell: ({ row }) => (
                <div>
                    <div className="font-medium">{row.original.full_name}</div>
                    <div className="text-xs text-muted-foreground">{row.original.nationality}</div>
                </div>
            ),
        },
        {
            accessorKey: 'email',
            header: 'Contact',
            cell: ({ row }) => (
                <div className="text-sm">
                    <div>{row.original.email}</div>
                    <div className="text-xs text-muted-foreground">{row.original.phone}</div>
                </div>
            ),
        },
        {
            accessorKey: 'vip_tier',
            header: 'VIP Tier',
            cell: ({ row }) => <Badge variant="outline">{humanizeEnum(row.original.vip_tier)}</Badge>,
        },
        {
            accessorKey: 'stays_count',
            header: 'Stays',
            cell: ({ row }) => <span className="tabular-nums">{row.original.stays_count}</span>,
        },
        {
            accessorKey: 'lifetime_spend',
            header: 'Lifetime Spend',
            cell: ({ row }) => (
                <span className="font-medium tabular-nums">{formatCurrency(row.original.lifetime_spend)}</span>
            ),
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) => (
                <div className="flex justify-end">
                    <Button type="button" variant="outline" size="sm" onClick={() => openEdit(row.original)}>
                        <PencilIcon className="mr-1.5 size-3.5" />
                        Edit
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AdminLayout
            title="Guests & CRM Directory"
            actions={
                <Button type="button" size="sm" onClick={openCreate}>
                    <PlusIcon className="mr-1.5 size-4" />
                    Add Guest
                </Button>
            }
        >
            <Head title="Guests · The Aurelia Grand Hotel" />
            <div className="px-4 lg:px-6">
                <DataTable
                    columns={columns}
                    data={guests}
                    searchPlaceholder="Search name, email, phone..."
                    filterColumn="vip_tier"
                    filterLabel="All Tiers"
                    filterOptions={[
                        { label: 'Standard', value: 'standard' },
                        { label: 'Silver', value: 'silver' },
                        { label: 'Gold', value: 'gold' },
                        { label: 'Platinum', value: 'platinum' },
                    ]}
                />
            </div>

            <Dialog open={modalTarget !== null} onOpenChange={(open) => !open && setModalTarget(null)}>
                <DialogContent className="max-w-lg">
                    <DialogHeader>
                        <DialogTitle>
                            {modalTarget === 'create' ? 'New Guest Profile' : `Edit ${modalTarget?.full_name}`}
                        </DialogTitle>
                        <DialogDescription>Manage identification, VIP tier, and guest preferences.</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={modalTarget === 'create' ? '/admin/guests' : `/admin/guests/${modalTarget?.id}`}
                        method={modalTarget === 'create' ? 'post' : 'put'}
                        onSuccess={() => setModalTarget(null)}
                    >
                        {({ errors, processing }) => (
                            <div className="grid grid-cols-2 gap-3">
                                <div className="col-span-2 flex flex-col gap-1.5">
                                    <Label htmlFor="g-name">Full Name</Label>
                                    <Input
                                        id="g-name"
                                        name="full_name"
                                        defaultValue={modalTarget !== 'create' ? modalTarget?.full_name : ''}
                                        required
                                    />
                                    {errors.full_name && <p className="text-xs text-destructive">{errors.full_name}</p>}
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="g-email">Email</Label>
                                    <Input
                                        id="g-email"
                                        name="email"
                                        type="email"
                                        defaultValue={modalTarget !== 'create' ? modalTarget?.email : ''}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="g-phone">Phone</Label>
                                    <Input
                                        id="g-phone"
                                        name="phone"
                                        defaultValue={modalTarget !== 'create' ? modalTarget?.phone : ''}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label>ID Type</Label>
                                    <input type="hidden" name="id_type" value={idType} />
                                    <Select value={idType} onValueChange={setIdType}>
                                        <SelectTrigger>
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            <SelectItem value="passport">Passport</SelectItem>
                                            <SelectItem value="ktp">KTP / National ID</SelectItem>
                                            <SelectItem value="driver_license">Driver License</SelectItem>
                                        </SelectContent>
                                    </Select>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="g-id-num">ID / Passport Number</Label>
                                    <Input
                                        id="g-id-num"
                                        name="id_number"
                                        defaultValue={modalTarget !== 'create' ? (modalTarget?.id_number ?? '') : ''}
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="g-nat">Nationality</Label>
                                    <Input
                                        id="g-nat"
                                        name="nationality"
                                        defaultValue={modalTarget !== 'create' ? modalTarget?.nationality : 'Indonesia'}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label>VIP Tier</Label>
                                    <input type="hidden" name="vip_tier" value={vipTier} />
                                    <Select value={vipTier} onValueChange={setVipTier}>
                                        <SelectTrigger>
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            <SelectItem value="standard">Standard</SelectItem>
                                            <SelectItem value="silver">Silver</SelectItem>
                                            <SelectItem value="gold">Gold</SelectItem>
                                            <SelectItem value="platinum">Platinum</SelectItem>
                                        </SelectContent>
                                    </Select>
                                </div>
                                <div className="col-span-2 flex flex-col gap-1.5">
                                    <Label htmlFor="g-pref">Stay Preferences / Notes</Label>
                                    <Textarea
                                        id="g-pref"
                                        name="preferences_notes"
                                        rows={2}
                                        defaultValue={
                                            modalTarget !== 'create' ? (modalTarget?.preferences_notes ?? '') : ''
                                        }
                                    />
                                </div>
                                <DialogFooter className="col-span-2 pt-2">
                                    <Button type="button" variant="outline" onClick={() => setModalTarget(null)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Saving...' : 'Save Guest'}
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
