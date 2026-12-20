-- Diagnostics sort by path and position, not by argument order.
-- RUN: not downto units b.vhd a.vhd 2>&1 | FileCheck %s
-- CHECK: a.vhd:9..10: error[DT0202]: no design unit work.x
-- CHECK-NEXT: b.vhd:9..10: error[DT0202]: no design unit work.y
-- FILE: a.vhd
use work.x.all;
entity a is
end;
-- FILE: b.vhd
use work.y.all;
entity b is
end;
