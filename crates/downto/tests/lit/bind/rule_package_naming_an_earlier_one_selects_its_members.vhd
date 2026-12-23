-- The twin of packages naming each other: when only the later package names
-- the earlier one, through its context clause and through an alias, both
-- select their members, and an alias of a type declares its literals.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: n -> work.pa.n@constant
-- CHECK: n -> work.pa.n@constant
-- CHECK: pa -> work.pa@package
-- CHECK-NEXT: t -> work.pa.t@type
-- CHECK: r -> work.pa.r@literal
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  constant n : integer := 0;
  type t is (r, s);
end package;
use work.pa.n;
package pb is
  alias h is n;
  alias u is work.pa.t;
  constant k : u := r;
end package;
