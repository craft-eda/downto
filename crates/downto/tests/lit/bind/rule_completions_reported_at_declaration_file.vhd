-- A declaration whose completion the package body lacks is reported at the
-- declaration, in the file of the package declaration, also when the body
-- is in another file. The path printed is the file the range lies in.
-- RUN: not downto bind pk.vhd pkb.vhd 2>&1 | FileCheck %s
-- CHECK: pk.vhd:26..27: error[DT0220]: procedure p has no body
-- CHECK-NEXT: pk.vhd:40..41: error[DT0220]: deferred constant k has no full declaration
-- CHECK-NEXT: pk.vhd:60..62: error[DT0220]: protected type pt has no body
-- CHECK-NOT: error
-- FILE: pk.vhd
package pk is
  procedure p;
  constant k : natural;
  type pt is protected
    procedure q;
  end protected;
end package;
-- FILE: pkb.vhd
package body pk is
end package body;
