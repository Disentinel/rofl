<?php

namespace Demo\Store;

abstract class Handler
{
    public function handle(string $line): bool
    {
        $this->write($line);
        return true;
    }

    abstract protected function write(string $line): void;
}

class FileHandler extends Handler
{
    protected function write(string $line): void
    {
        file_put_contents('/tmp/demo.log', $line, FILE_APPEND);
    }
}
