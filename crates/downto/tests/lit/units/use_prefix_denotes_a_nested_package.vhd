-- The prefix of a use clause name may be a package made visible by an
-- earlier use clause, including one nested in a library package
-- (LRM 12.4): no DT0200. NVC 1.23.1 and GHDL 6.1.0 both analyse this.
-- RUN: downto units outer.vhd user.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.outer package outer.vhd:0..94
-- CHECK-NEXT: work.user entity user.vhd:37..56
-- CHECK-NEXT: deps work.outer
-- CHECK-NEXT: arch arch user.vhd:57..169
-- CHECK-NEXT: deps work.user
-- CHECK-NEXT: work.user2 entity user.vhd:207..227
-- CHECK-NEXT: deps work.outer
-- CHECK-NEXT: order work.outer
-- CHECK-NEXT: order work.user
-- CHECK-NEXT: order work.user2
-- CHECK-NEXT: order work.user(arch)
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package inner is
    constant k : integer := 3;
  end package;
end package;
-- FILE: user.vhd
use work.outer.inner;
use inner.all;
entity user is end;
architecture arch of user is
  constant m : integer := k;
begin
  assert m = 3 report "m" severity failure;
end;
use work.outer.all;
use inner.k;
entity user2 is end;
