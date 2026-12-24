-- A component name must denote a component (LRM 7.3.1, 11.7.1): an alias of
-- a signal, of an element of one or of an entity does not. An alias whose
-- own name does not resolve is reported there alone. A listed label must be
-- an instance of the component the alias denotes (LRM 7.3.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:346..353: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:361..363: error[DT0218]: u1 is an instance of component c1, not of component c2
-- CHECK-NEXT: t.vhd:448..450: error[DT0218]: sa denotes alias sa, not a component
-- CHECK-NEXT: t.vhd:513..515: error[DT0218]: sa denotes alias sa, not a component or a procedure
-- CHECK-NEXT: t.vhd:534..536: error[DT0218]: se denotes alias se, not a component
-- CHECK-NEXT: t.vhd:555..557: error[DT0218]: en denotes alias en, not a component
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component c1 is
  end component;
  component c2 is
  end component;
  signal s : bit_vector(0 to 1);
  alias a1 is c1;
  alias a2 is c2;
  alias sa is s;
  alias se is s(0);
  alias en is work.leaf;
  alias bad is missing;
  for u1 : a2 use entity work.leaf(rtl);
  for u2 : a1 use entity work.leaf(rtl);
  for u3 : sa use entity work.leaf(rtl);
begin
  u1 : c1;
  u2 : a1;
  u3 : sa;
  u4 : component se;
  u5 : component en;
  u6 : component bad;
  u7 : bad;
end architecture;
