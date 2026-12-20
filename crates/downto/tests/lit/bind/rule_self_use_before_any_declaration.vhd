-- A use clause of a package's declarative part that names the package itself
-- is an error even as the first item of the declarative part; it is not part
-- of the context clause (LRM 12.4, 13.5).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:19..23: error[DT0209]: a package cannot use itself
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  use work.p.c;
  constant c : bit := '1';
end package;
