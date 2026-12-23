-- A library package is elaborated at the start of the first block that uses
-- it, before the header of that block (LRM 14.2): used first by an instance
-- after the one whose generic its constant names, the package reads the
-- generic in order. The constant has no value in the hierarchy, as the
-- values of a library package are those of its own evaluation.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   first: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:   second: work.user(a)
-- CHECK-NEXT:     generic u : ?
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
  first : entity work.leaf;
  second : entity work.user;
end architecture;
