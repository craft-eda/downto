-- A library name is visible only after a library clause that precedes it.
-- RUN: not downto units util=p.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: u.vhd:4..8: error[DT0200]: library util is not visible here
-- FILE: p.vhd
package p is
end;
-- FILE: u.vhd
use util.p.all;
library util;
entity u is
end;
