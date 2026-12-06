import { Form, Head, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { PublicLayout } from '@/layouts/PublicLayout';

export default function Login() {
    return (
        <PublicLayout>
            <Head title="Sign In · The Aurelia Grand Hotel" />
            <div className="mx-auto flex min-h-[calc(100vh-9rem)] max-w-md items-center px-4 py-12">
                <Card className="w-full">
                    <CardHeader>
                        <CardTitle>Sign In</CardTitle>
                        <CardDescription>Access your guest bookings or the hotel operations portal.</CardDescription>
                    </CardHeader>
                    <Form action="/login" method="post">
                        {({ errors, processing }) => (
                            <>
                                <CardContent className="flex flex-col gap-4">
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="email">Email Address</Label>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            required
                                            autoFocus
                                            placeholder="name@company.com"
                                        />
                                        {errors.email && <p className="text-xs text-destructive">{errors.email}</p>}
                                    </div>
                                    <div className="flex flex-col gap-2">
                                        <Label htmlFor="password">Password</Label>
                                        <Input
                                            id="password"
                                            name="password"
                                            type="password"
                                            required
                                            placeholder="Enter your password"
                                        />
                                        {errors.password && (
                                            <p className="text-xs text-destructive">{errors.password}</p>
                                        )}
                                    </div>
                                    <div className="flex items-center gap-2">
                                        <Checkbox id="remember" name="remember" value="true" />
                                        <Label htmlFor="remember" className="text-sm font-normal">
                                            Keep me signed in on this device
                                        </Label>
                                    </div>
                                </CardContent>
                                <CardFooter className="flex flex-col gap-3 pt-4">
                                    <Button type="submit" className="w-full" disabled={processing}>
                                        {processing ? 'Signing in...' : 'Sign In'}
                                    </Button>
                                    <p className="text-center text-xs text-muted-foreground">
                                        New guest?{' '}
                                        <Link href="/register" className="font-medium text-foreground underline">
                                            Create a guest account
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
