-- Each port is associated once, wholly or by its elements, by at most as
-- many positional actuals as there are ports, and the associations of a
-- formal associated individually are contiguous (LRM 6.5.7.1, 6.5.7.3).
-- NVC 1.23.1 and GHDL 6.1.0 reject the first four instances; GHDL 6.1.0
-- rejects the record element given twice, which NVC 1.23.1 accepts.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:402..403: error[DT0369]: port i is associated more than once (LRM 6.5.7.3)
-- CHECK-NEXT: t.vhd:468..472: error[DT0369]: port v is associated more than once (LRM 6.5.7.3)
-- CHECK-NEXT: t.vhd:550..551: error[DT0369]: too many actuals: the port list has 4 ports (LRM 6.5.7.3)
-- CHECK-NEXT: t.vhd:605..608: error[DT0369]: the individual associations of port r must form one contiguous sequence (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:699..702: error[DT0369]: port r is associated more than once (LRM 6.5.7.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
end package;

use work.p.all;
entity sub is
  port (i : in bit; o : out bit; v : in bit_vector(0 to 1); r : in pair);
end;
architecture a of sub is
begin
end;

entity e is
end;
architecture a of e is
  signal s, t : bit;
  signal w : bit_vector(0 to 1);
begin
  u1 : entity work.sub port map (i => s, o => t, v => w, r.a => s, r.b => t, i => t);
  u2 : entity work.sub port map (i => s, o => t, v => w, v(0) => s, r.a => s, r.b => t);
  u3 : entity work.sub port map (s, t, w, (s, t), s);
  u4 : entity work.sub port map (r.a => s, i => s, r.b => t, o => t, v => w);
  u5 : entity work.sub port map (i => s, o => t, v => w, r.a => s, r.a => t, r.b => t);
end;
