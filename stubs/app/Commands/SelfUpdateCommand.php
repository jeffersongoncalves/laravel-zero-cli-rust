<?php

namespace App\Commands;

use JeffersonGoncalves\LaravelZero\SelfUpdate\PharUpdater;
use JeffersonGoncalves\LaravelZero\SelfUpdate\SelfUpdateCommand as BaseSelfUpdateCommand;

class SelfUpdateCommand extends BaseSelfUpdateCommand
{
    protected $description = 'Update the {{binary}} CLI to the latest version';

    protected function githubRepo(): string
    {
        return '{{vendor}}/{{repo}}';
    }

    protected function assetName(): string
    {
        return '{{binary}}.phar';
    }

    protected function tempPrefix(): string
    {
        return '{{tempPrefix}}';
    }

    protected function currentVersion(): string
    {
        return (string) config('app.version', 'unreleased');
    }

    protected function makeUpdater(): PharUpdater
    {
        return $this->getLaravel()->make(PharUpdater::class);
    }
}
