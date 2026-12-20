-- A component configuration may leave its instance unbound with use open
-- (LRM 7.3.2.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 241..244 top -> work.top@entity
-- CHECK-NEXT: 254..257 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 266..267 u -> work.top(rtl).u@label
-- CHECK-NEXT: 270..274 comp -> work.top(rtl).comp@component
-- CHECK-NOT: unresolved
-- FILE: e.vhd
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
      use open;
    end for;
  end for;
end;
