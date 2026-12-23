-- A library package is elaborated at the start of the first block that uses
-- it (LRM 14.2): used first by an instance before the one whose generic its
-- constant names, the package reads the generic too early, though a later
-- instance uses it too.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   second: work.user(a)
-- CHECK-NEXT:     generic u : ?
-- CHECK-NEXT:   first: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:   third: work.user(a)
-- CHECK-NEXT:     generic u : ?
-- CHECK-NEXT: t.vhd:41..78: error[DT0465]: g at :top:first:g is not yet elaborated where the external name is read during elaboration: the package is elaborated at the start of :top:second, which uses it (LRM 14.2) (in package @work.pk)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  constant kc : integer := << constant .top.first.g : integer >>;
end package;
entity leaf is generic (g : integer := 3); end entity;
architecture a of leaf is begin end architecture;
use work.pk.all;
entity user is generic (u : integer := kc); end entity;
architecture a of user is begin end architecture;
entity top is end entity;
architecture rtl of top is
begin
  second : entity work.user;
  first : entity work.leaf;
  third : entity work.user;
end architecture;
