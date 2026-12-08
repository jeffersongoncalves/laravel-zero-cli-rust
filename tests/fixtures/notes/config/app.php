<?php

use App\Providers\AppServiceProvider;

return [

    'name' => 'Obsidian Notes CLI',

    'version' => app('git.version'),

    'env' => 'development',

    'providers' => [
        AppServiceProvider::class,
    ],

];
