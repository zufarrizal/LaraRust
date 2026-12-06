import { Form, Head, router, usePage } from '@inertiajs/react';
import { CheckCircle2Icon, PlayIcon, PlusIcon } from 'lucide-react';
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
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import { type Room, type SharedProps, humanizeEnum, statusBadgeClass } from '@/types/hotel';

interface HousekeepingRow {
    id: number;
    room_id: number;
    room_number: string;
    floor: number;
    room_type_name: string;
    room_status: string;
    assigned_to_user_id: number | null;
    assignee_name: string | null;
    task_type: string;
    priority: string;
    status: string;
    notes: string | null;
}

interface StaffOption {
    id: number;
    name: string;
}

interface HousekeepingIndexProps {
    tasks: HousekeepingRow[];
    rooms: Room[];
    attendants: StaffOption[];
}

export default function HousekeepingIndex({ tasks, rooms, attendants }: HousekeepingIndexProps) {
    const canFrontDesk = Boolean(usePage<SharedProps>().props.auth?.user?.can_manage_front_desk);
    const [createOpen, setCreateOpen] = useState(false);
    const [roomId, setRoomId] = useState(rooms[0] ? String(rooms[0].id) : '');
    const [assigneeId, setAssigneeId] = useState('unassigned');
    const [taskType, setTaskType] = useState('checkout_clean');
    const [priority, setPriority] = useState('high');

    function updateTaskStatus(taskId: number, status: string) {
        router.patch(`/admin/housekeeping/${taskId}`, { status }, { preserveScroll: true });
    }

    const columns: HotelColumnDef<HousekeepingRow>[] = [
        {
            accessorKey: 'room_number',
            header: 'Room',
            cell: ({ row }) => (
                <div>
                    <div className="font-medium">
                        Room {row.original.room_number} (Fl {row.original.floor})
                    </div>
                    <div className="text-xs text-muted-foreground">{row.original.room_type_name}</div>
                </div>
            ),
        },
        {
            accessorKey: 'task_type',
            header: 'Task Type',
            cell: ({ row }) => <span>{humanizeEnum(row.original.task_type)}</span>,
        },
        {
            accessorKey: 'priority',
            header: 'Priority',
            cell: ({ row }) => (
                <Badge variant="outline" className={statusBadgeClass(row.original.priority)}>
                    {humanizeEnum(row.original.priority)}
                </Badge>
            ),
        },
        {
            accessorKey: 'status',
            header: 'Task Status',
            cell: ({ row }) => (
                <Badge variant="outline" className={statusBadgeClass(row.original.status)}>
                    {humanizeEnum(row.original.status)}
                </Badge>
            ),
        },
        {
            accessorKey: 'room_status',
            header: 'Room Status',
            cell: ({ row }) => (
                <Badge variant="outline" className={statusBadgeClass(row.original.room_status)}>
                    {humanizeEnum(row.original.room_status)}
                </Badge>
            ),
        },
        {
            accessorKey: 'assignee_name',
            header: 'Attendant',
            cell: ({ row }) => row.original.assignee_name ?? 'Unassigned',
        },
        {
            id: 'actions',
            header: '',
            cell: ({ row }) => (
                <div className="flex justify-end gap-1.5">
                    {row.original.status === 'pending' && (
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => updateTaskStatus(row.original.id, 'in_progress')}
                        >
                            <PlayIcon className="mr-1.5 size-3.5" />
                            Start
                        </Button>
                    )}
                    {(row.original.status === 'pending' ||
                        row.original.status === 'in_progress' ||
                        row.original.status === 'inspected') && (
                        <Button type="button" size="sm" onClick={() => updateTaskStatus(row.original.id, 'completed')}>
                            <CheckCircle2Icon className="mr-1.5 size-3.5" />
                            Mark Ready
                        </Button>
                    )}
                </div>
            ),
        },
    ];

    return (
        <AdminLayout
            title="Housekeeping Operations"
            actions={
                canFrontDesk ? (
                    <Button type="button" size="sm" onClick={() => setCreateOpen(true)}>
                        <PlusIcon className="mr-1.5 size-4" />
                        Dispatch Task
                    </Button>
                ) : undefined
            }
        >
            <Head title="Housekeeping · The Aurelia Grand Hotel" />
            <div className="px-4 lg:px-6">
                <DataTable
                    columns={columns}
                    data={tasks}
                    searchPlaceholder="Search room number or attendant..."
                    filterColumn="status"
                    filterLabel="All Tasks"
                    filterOptions={[
                        { label: 'Pending', value: 'pending' },
                        { label: 'In Progress', value: 'in_progress' },
                        { label: 'Completed', value: 'completed' },
                    ]}
                />
            </div>

            <Dialog open={createOpen} onOpenChange={setCreateOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Dispatch Housekeeping Task</DialogTitle>
                        <DialogDescription>
                            Completing a cleaning task automatically restores Dirty/Cleaning rooms to Available.
                        </DialogDescription>
                    </DialogHeader>
                    <Form action="/admin/housekeeping" method="post" onSuccess={() => setCreateOpen(false)}>
                        {({ processing }) => (
                            <div className="space-y-4">
                                <div className="grid grid-cols-2 gap-3">
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Room</Label>
                                        <input type="hidden" name="room_id" value={roomId} />
                                        <Select value={roomId} onValueChange={setRoomId}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {rooms.map((r) => (
                                                    <SelectItem key={r.id} value={String(r.id)}>
                                                        Room {r.room_number} ({humanizeEnum(r.status)})
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Assign Attendant</Label>
                                        {assigneeId !== 'unassigned' && (
                                            <input type="hidden" name="assigned_to_user_id" value={assigneeId} />
                                        )}
                                        <Select value={assigneeId} onValueChange={setAssigneeId}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="unassigned">Unassigned</SelectItem>
                                                {attendants.map((a) => (
                                                    <SelectItem key={a.id} value={String(a.id)}>
                                                        {a.name}
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Task Type</Label>
                                        <input type="hidden" name="task_type" value={taskType} />
                                        <Select value={taskType} onValueChange={setTaskType}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="checkout_clean">Check-Out Clean</SelectItem>
                                                <SelectItem value="stayover_refresh">Stayover Refresh</SelectItem>
                                                <SelectItem value="deep_clean">Deep Clean</SelectItem>
                                                <SelectItem value="maintenance_check">Maintenance Check</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Label>Priority</Label>
                                        <input type="hidden" name="priority" value={priority} />
                                        <Select value={priority} onValueChange={setPriority}>
                                            <SelectTrigger>
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="low">Low</SelectItem>
                                                <SelectItem value="normal">Normal</SelectItem>
                                                <SelectItem value="high">High</SelectItem>
                                                <SelectItem value="urgent">Urgent</SelectItem>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="hk-notes">Notes</Label>
                                    <Textarea id="hk-notes" name="notes" rows={2} />
                                </div>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setCreateOpen(false)}>
                                        Cancel
                                    </Button>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Dispatching...' : 'Create Task'}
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
