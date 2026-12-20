-- Only packages and package instances have selectable members.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:26..27: error[DT0204]: work.e is an entity, expected a package
-- FILE: e.vhd
entity e is
end;
use work.e.all;
package p is
end;
