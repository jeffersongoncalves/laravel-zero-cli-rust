<?php

namespace App\Providers;

use Illuminate\Support\ServiceProvider;
use JeffersonGoncalves\LaravelZero\SelfUpdate\PharUpdater;

class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        //
    }

    public function register(): void
    {
        $this->app->singleton(PharUpdater::class, fn () => new PharUpdater(
            githubRepo: 'acme/My-Tool-cli-x-cli',
            assetName: 'My-Tool-cli-x.phar',
            tempPrefix: 'my_tool_cli_x_',
            currentVersion: (string) config('app.version', 'unreleased'),
        ));
    }
}
