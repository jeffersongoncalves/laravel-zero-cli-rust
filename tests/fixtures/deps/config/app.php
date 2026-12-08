<?php

use App\Providers\AppServiceProvider;

return [

    'name' => 'Deps CLI',

    'version' => app('git.version'),

    'env' => 'development',

    'providers' => [
        AppServiceProvider::class,
    ],

];
