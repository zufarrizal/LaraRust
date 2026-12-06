import { Link, usePage } from '@inertiajs/react';
import {
    BedDoubleIcon,
    Building2Icon,
    CalendarRangeIcon,
    GlobeIcon,
    Grid3X3Icon,
    LayoutDashboardIcon,
    MoonStarIcon,
    ShieldCheckIcon,
    SparklesIcon,
    UsersIcon,
} from 'lucide-react';
import * as React from 'react';

import { NavMain } from '@/components/nav-main';
import { NavSecondary } from '@/components/nav-secondary';
import { NavUser } from '@/components/nav-user';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import type { SharedProps } from '@/types/hotel';

export function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
    const page = usePage<SharedProps>();
    const user = page.props.auth?.user;

    const navMain = [
        {
            title: 'Dashboard',
            url: '/admin/dashboard',
            icon: <LayoutDashboardIcon />,
            visible: Boolean(user?.is_staff),
        },
        {
            title: 'Reservations',
            url: '/admin/reservations',
            icon: <CalendarRangeIcon />,
            visible: Boolean(user?.can_manage_front_desk),
        },
        {
            title: 'Room Rack',
            url: '/admin/room-rack',
            icon: <Grid3X3Icon />,
            visible: Boolean(user?.is_staff),
        },
        {
            title: 'Housekeeping',
            url: '/admin/housekeeping',
            icon: <SparklesIcon />,
            visible: Boolean(user?.is_staff),
        },
        {
            title: 'Guests Directory',
            url: '/admin/guests',
            icon: <UsersIcon />,
            visible: Boolean(user?.can_manage_front_desk),
        },
        {
            title: 'Rooms & Rates',
            url: '/admin/rooms',
            icon: <BedDoubleIcon />,
            visible: Boolean(user?.is_staff),
        },
        {
            title: 'Night Audit',
            url: '/admin/night-audit',
            icon: <MoonStarIcon />,
            visible: Boolean(user?.can_manage_front_desk),
        },
        {
            title: 'Staff & Access',
            url: '/admin/staff',
            icon: <ShieldCheckIcon />,
            visible: Boolean(user?.is_admin),
        },
    ].filter((item) => item.visible);

    const navSecondary = [
        {
            title: 'Public Booking Site',
            url: '/',
            icon: <GlobeIcon />,
        },
    ];

    return (
        <Sidebar collapsible="offcanvas" {...props}>
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton asChild className="data-[slot=sidebar-menu-button]:p-1.5!">
                            <Link href="/admin/dashboard">
                                <Building2Icon className="size-5!" />
                                <span className="text-base font-semibold">The Aurelia Grand</span>
                            </Link>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarHeader>
            <SidebarContent>
                <NavMain
                    items={navMain}
                    currentPath={page.url}
                    canCreateBooking={Boolean(user?.can_manage_front_desk)}
                />
                <NavSecondary items={navSecondary} className="mt-auto" />
            </SidebarContent>
            <SidebarFooter>{user && <NavUser user={user} />}</SidebarFooter>
        </Sidebar>
    );
}
