<?php

use App\Providers\AppServiceProvider;

return [

    'name' => 'MyToolCliX CLI',

    'version' => app('git.version'),

    'env' => 'development',

    'providers' => [
        AppServiceProvider::class,
    ],

];
