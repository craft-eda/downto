-- A port associated twice does not hide another port that has no actual
-- and no default (LRM 6.5.7.3, 6.5.6.3). NVC 1.23.1 reports both; GHDL
-- 6.1.0 reports the repeated port only.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:267..268: error[DT0367]: port j of mode in has no actual, and it has no default (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:275..276: error[DT0369]: port i is associated more than once (LRM 6.5.7.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (i : in bit; j : in bit; o : out bit);
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
  signal s, t : bit;
begin
  -- i is associated twice, and j, without a default, not at all.
  u1 : entity work.sub port map (i => s, i => s, o => t);
end;
