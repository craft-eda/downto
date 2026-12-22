-- An instance no component configuration names has an implicit one, after
-- the explicit items of its block configuration (LRM 3.4.2), and an
-- unbound one an implicit default binding indication there (3.4.3), whose
-- visibility is that place's (7.3.3): within the scope of the use clauses
-- of the configuration declaration and of the block configuration. In the
-- implicit block configuration of a block statement, the place also lies
-- within the scope of the declarations of the block.
-- RUN: downto elab --top work.cfg lib2=lib2.vhd t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u: lib2.c(x) [component c]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   w: lib2.c(x) [component c]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   v: lib2.k(y) [component k]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     n: lib2.m(z) [component m]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     p: lib2.c(x) [component c]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
  port (d : in bit);
end entity;
architecture x of c is
begin
end architecture;
entity k is
  port (d : in bit);
end entity;
architecture y of k is
begin
end architecture;
entity m is
  port (d : in bit);
end entity;
architecture z of m is
begin
end architecture;
-- FILE: t.vhd
library lib2;
entity top is
end entity;
architecture rtl of top is
  component c is
    port (d : in bit);
  end component;
  component k is
    port (d : in bit);
  end component;
  component m is
    port (d : in bit);
  end component;
  signal s : bit;
begin
  u : c port map (d => s);
  w : c port map (d => s);
  v : k port map (d => s);
  b : block
    use lib2.m;
  begin
    n : m port map (d => s);
    p : c port map (d => s);
  end block;
end architecture;
library lib2;
use lib2.k;
configuration cfg of top is
  for rtl
    use lib2.c;
    for u : c
    end for;
  end for;
end configuration;
