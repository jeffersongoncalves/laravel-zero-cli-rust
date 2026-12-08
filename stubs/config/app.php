<?php

use App\Providers\AppServiceProvider;

return [

    'name' => '{{appName}}',

    'version' => app('git.version'),

    'env' => 'development',

    'providers' => [
        AppServiceProvider::class,
    ],

];
