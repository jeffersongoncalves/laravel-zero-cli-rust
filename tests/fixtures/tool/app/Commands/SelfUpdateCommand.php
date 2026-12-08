<?php

namespace App\Commands;

use JeffersonGoncalves\LaravelZero\SelfUpdate\PharUpdater;
use JeffersonGoncalves\LaravelZero\SelfUpdate\SelfUpdateCommand as BaseSelfUpdateCommand;

class SelfUpdateCommand extends BaseSelfUpdateCommand
{
    protected $description = 'Update the My-Tool-cli-x CLI to the latest version';

    protected function githubRepo(): string
    {
        return 'acme/My-Tool-cli-x-cli';
    }

    protected function assetName(): string
    {
        return 'My-Tool-cli-x.phar';
    }

    protected function tempPrefix(): string
    {
        return 'my_tool_cli_x_';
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
