-- STD is implicitly visible, but its units must be supplied or assumed.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:8..14: error[DT0202]: no design unit std.textio
-- FILE: e.vhd
use std.textio.all;
entity e is
end;
