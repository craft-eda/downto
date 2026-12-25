-- The full declaration of a deferred constant is in the body of the package
-- that declares it (LRM 4.8), not in that of the package around it: inner.k
-- is 2, whatever the constant k of the body of outer is.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal s : bit_vector(0 to 2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package outer is
  package inner is
    constant k : natural;
  end package;
end package;
package body outer is
  constant k : natural := 9;
  package body inner is
    constant k : natural := 2;
  end package body;
end package body;
entity top is
end entity;
architecture a of top is
  signal s : bit_vector(0 to work.outer.inner.k);
begin
end architecture;
