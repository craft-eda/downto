-- A bundled library cannot be assumed external, which would hide misspelt units.
-- RUN: not --status 2 downto units --assume-lib std e.vhd 2>&1 | FileCheck %s
-- CHECK: downto: --assume-lib std names a bundled library; add --std=none to supply it yourself
-- FILE: e.vhd
use std.textoi.all;
entity e is
end;
