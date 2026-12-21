-- Individual associations of a formal that are not contiguous (LRM
-- 6.5.7.1) are reported once; the element they leave out is not reported
-- as well. NVC 1.23.1 and GHDL 6.1.0 report the split only.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:432..435: error[DT0369]: the individual associations of port o must form one contiguous sequence (LRM 6.5.7.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type trio is record
    a, b, c : bit;
  end record;
end package;
use work.p.all;
entity sub is
  port (o : out trio; j : in bit);
end;
architecture a of sub is
begin
end;
use work.p.all;
entity e is
end;
architecture a of e is
  signal s : bit;
begin
  -- The associations of o are split, which is reported; the element c
  -- they leave out is not reported again.
  u1 : entity work.sub port map (o.a => s, j => s, o.b => s);
end;
