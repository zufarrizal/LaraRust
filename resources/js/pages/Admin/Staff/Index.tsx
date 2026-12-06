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
import { AdminLayout } from '@/layouts/AdminLayout';
import { type UserRole, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface StaffRow {
    id: number;
    name: string;
    email: string;
    phone: string | null;
    role: UserRole;
    is_active: boolean;
}

export default function StaffIndex({ staff }: { staff: StaffRow[] }) {
    const [createOpen, setCreateOpen] = useState(false);
    const [editTarget, setEditTarget] = useState<StaffRow | null>(null);
    const [createRole, setCreateRole] = useState<string>('receptionist');
    const [editRole, setEditRole] = useState<string>('receptionist');
    const [editActive, setEditActive] = useState<string>('true');

    function openEdit(member: StaffRow) {
        setEditRole(member.role);
        setEditActive(member.is_active ? 'true' : 'false');
        setEditTarget(member);
    }

    const columns: HotelColumnDef<StaffRow>[] = [
        {
            accessorKey: 'name',
            header: 'Staff Member',
            cell: ({ row }) => (
                <div>
                    <div className="font-medium">{row.original.name}</div>
                    <div className="text-xs text-muted-foreground">{row.original.email}</div>
                </div>
            ),
        },
        {
            accessorKey: 'phone',
            header: 'Phone',
            cell: ({ row }) => row.original.phone ?? '—',
        },
        {
            accessorKey: 'role',
            header: 'Role',
            cell: ({ row }) => <Badge variant="outline">{humanizeEnum(row.original.role)}</Badge>,
        },
        {
            accessorKey: 'is_active',
            header: 'Status',
            cell: ({ row }) => (
                <Badge
                    variant="outline"
                    className={statusBadgeClass(row.original.is_active ? 'available' : 'cancelled')}
                >
                    {row.original.is_active ? 'Active' : 'Inactive'}
                </Badge>
            ),
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) => (
                <div className="flex justify-end">
                    <Button type="button" variant="outline" size="sm" onClick={() => openEdit(row.original)}>
                        <PencilIcon className="mr-1.5 size-3.5" />
                        Manage
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AdminLayout
            title="Staff & Access Control"
            actions={
                <Button type="button" size="sm" onClick={() => setCreateOpen(true)}>
                    <PlusIcon className="mr-1.5 size-4" />
                    Provision Staff
                </Button>
            }
        >
            <Head title="Staff & Access · The Aurelia Grand Hotel" />
            <div className="px-4 lg:px-6">
                <DataTable
                    columns={columns}
                    data={staff}
                    searchPlaceholder="Search staff name or email..."
                    filterColumn="role"
                    filterLabel="All Roles"
                    filterOptions={[
                        { label: 'Admin', value: 'admin' },
                        { label: 'Receptionist', value: 'receptionist' },
                        { label: 'Housekeeping', value: 'housekeeping' },
                    ]}
                />
            </div>

            {/* Invite-Only Staff Provisioning Modal */}
            <Dialog open={createOpen} onOpenChange={setCreateOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Provision Staff Account</DialogTitle>
                        <DialogDescription>
                            Staff roles are invite-only and cannot be self-registered through the public portal.
                        </DialogDescription>
                    </DialogHeader>
                    <Form action="/admin/staff" method="post" onSuccess={() => setCreateOpen(false)}>
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="st-name">Full Name</Label>
                                    <Input id="st-name" name="name" required />
                                    {errors.name && <p className="text-xs text-destructive">{errors.name}</p>}
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="st-email">Work Email</Label>
                                    <Input id="st-email" name="email" type="email" required />
                                    {errors.email && <p className="text-xs text-destructive">{errors.email}</p>}
                                </div>
                                <div className="grid grid-cols-2 gap-3">
                                    <div className="flex flex-col gap-1.5">
                                        <Label htmlFor="st-phone">Phone</Label>
                                        <Input id="st-phone" name="phone" />
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Assigned Role</Label>
                                        <input type="hidden" name="role" value={createRole} />
                                        <Select value={createRole} onValueChange={setCreateRole}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="receptionist">Receptionist</SelectItem>
                                                <SelectItem value="housekeeping">Housekeeping</SelectItem>
                                                <SelectItem value="admin">Administrator</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="st-pass">Initial Password</Label>
                                    <Input id="st-pass" name="password" type="password" required />
                                    {errors.password && <p className="text-xs text-destructive">{errors.password}</p>}
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setCreateOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Creating...' : 'Create Staff Account'}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            {/* Edit Staff Role / Status Modal */}
            <Dialog open={editTarget !== null} onOpenChange={(open) => !open && setEditTarget(null)}>
                <DialogContent>
                    {editTarget && (
                        <>
                            <DialogHeader>
                                <DialogTitle>Manage Access · {editTarget.name}</DialogTitle>
                                <DialogDescription>{editTarget.email}</DialogDescription>
                            </DialogHeader>
                            <Form
                                action={`/admin/staff/${editTarget.id}`}
                                method="patch"
                                onSuccess={() => setEditTarget(null)}
                            >
                                {({ errors, processing }) => (
                                    <div className="space-y-4">
                                        <div className="flex flex-col gap-1.5">
                                            <Label>Role</Label>
                                            <input type="hidden" name="role" value={editRole} />
                                            <Select value={editRole} onValueChange={setEditRole}>
                                                <SelectTrigger>
                                                    <SelectValue />
                                                </SelectTrigger>
                                                <SelectContent>
                                                    <SelectItem value="receptionist">Receptionist</SelectItem>
                                                    <SelectItem value="housekeeping">Housekeeping</SelectItem>
                                                    <SelectItem value="admin">Administrator</SelectItem>
                                                </SelectContent>
                                            </Select>
                                        </div>
                                        <div className="flex flex-col gap-1.5">
                                            <Label>Account Status</Label>
                                            <input type="hidden" name="is_active" value={editActive} />
                                            <Select value={editActive} onValueChange={setEditActive}>
                                                <SelectTrigger>
                                                    <SelectValue />
                                                </SelectTrigger>
                                                <SelectContent>
                                                    <SelectItem value="true">Active</SelectItem>
                                                    <SelectItem value="false">Inactive (Disabled)</SelectItem>
                                                </SelectContent>
                                            </Select>
                                            {errors.is_active && (
                                                <p className="text-xs text-destructive">{errors.is_active}</p>
                                            )}
                                        </div>
                                        <DialogFooter>
                                            <Button type="button" variant="outline" onClick={() => setEditTarget(null)}>
                                                Cancel
                                            </Button>
                                            <Button type="submit" disabled={processing}>
                                                {processing ? 'Updating...' : 'Save Access'}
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
