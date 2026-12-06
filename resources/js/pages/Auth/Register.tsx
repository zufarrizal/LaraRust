import { Form, Head, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { PublicLayout } from '@/layouts/PublicLayout';

export default function Register() {
    return (
        <PublicLayout>
            <Head title="Create Guest Account · The Aurelia Grand Hotel" />
            <div className="mx-auto flex min-h-[calc(100vh-9rem)] max-w-md items-center px-4 py-12">
                <Card className="w-full">
                    <CardHeader>
                        <CardTitle>Create Guest Account</CardTitle>
                        <CardDescription>
                            Manage your reservations, view digital folios, and streamline check-in.
                        </CardDescription>
                    </CardHeader>
                    <Form action="/register" method="post">
                        {({ errors, processing }) => (
                            <>
                                <CardContent className="flex flex-col gap-4">
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="name">Full Name</Label>
                                        <Input id="name" name="name" required placeholder="Daniel Hartono" />
                                        {errors.name && <p className="text-xs text-destructive">{errors.name}</p>}
                                    </div>
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="email">Email Address</Label>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            required
                                            placeholder="daniel@company.com"
                                        />
                                        {errors.email && <p className="text-xs text-destructive">{errors.email}</p>}
                                    </div>
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="phone">Mobile Phone</Label>
                                        <Input id="phone" name="phone" required placeholder="+62 811-8809-3120" />
                                        {errors.phone && <p className="text-xs text-destructive">{errors.phone}</p>}
                                    </div>
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="password">Password</Label>
                                        <Input id="password" name="password" type="password" required />
                                        {errors.password && (
                                            <p className="text-xs text-destructive">{errors.password}</p>
                                        )}
                                    </div>
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="password_confirmation">Confirm Password</Label>
                                        <Input
                                            id="password_confirmation"
                                            name="password_confirmation"
                                            type="password"
                                            required
                                        />
                                    </div>
                                </CardContent>
                                <CardFooter className="flex flex-col gap-3 pt-4">
                                    <Button type="submit" className="w-full" disabled={processing}>
                                        {processing ? 'Creating account...' : 'Create Account'}
                                    </Button>
                                    <p className="text-center text-xs text-muted-foreground">
                                        Already registered?{' '}
                                        <Link href="/login" className="font-medium text-foreground underline">
                                            Sign in
                                        </Link>
                                    </p>
                                </CardFooter>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </PublicLayout>
    );
}
