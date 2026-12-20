-- A unit cannot use itself.
-- RUN: not downto units p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:9..10: error[DT0211]: design unit work.p depends on itself
-- FILE: p.vhd
use work.p.all;
package p is
end;
