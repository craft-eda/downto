-- In a component configuration's binding indication the formals are the bound
-- entity's generics and ports, while actuals may name the component's local
-- generics and ports and declarations of the configured block (LRM 3.4.3,
-- 7.3.2.2, 12.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 349..352 top -> work.top@entity
-- CHECK-NEXT: 362..365 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 374..375 u -> work.top(rtl).u@label
-- CHECK-NEXT: 378..382 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 400..404 work -> work@library
-- CHECK-NEXT: 405..409 leaf -> work.leaf@entity
-- CHECK-NEXT: 410..411 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 426..427 w -> formal work.leaf.w@generic
-- CHECK-NEXT: 431..432 w -> work.top(rtl).comp.w@generic
-- CHECK-NEXT: 435..436 k -> work.top.k@generic
-- CHECK-NEXT: 448..449 i -> formal work.leaf.i@port
-- CHECK-NEXT: 453..454 i -> work.top(rtl).comp.i@port
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  generic (w : natural := 1);
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
entity top is
  generic (k : natural := 1);
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
    port (i : in bit);
  end component;
  signal s : bit;
begin
  u : comp port map (s);
end;
configuration c of top is
  for rtl
    for u : comp
      use entity work.leaf(a) generic map (w => w + k) port map (i => i);
    end for;
  end for;
end;
