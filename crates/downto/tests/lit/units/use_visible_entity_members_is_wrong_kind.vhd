-- Selecting from a use-visible unit requires a package, as for library.unit.all.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:33..38: error[DT0204]: work.e is an entity, expected a package
-- FILE: e.vhd
entity e is
end;
use work.e;
use e.all;
package p is
end;
