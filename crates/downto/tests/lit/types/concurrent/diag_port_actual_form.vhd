-- A port of mode in may take an expression; a port of another mode takes
-- a static signal name or open (LRM 6.5.6.3, 6.5.7.3). NVC 1.23.1 and GHDL
-- 6.1.0 reject each instance.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:335..336: error[DT0365]: c is a constant: the actual of port o of mode out must be a signal (LRM 6.5.7.3, 6.5.6.3)
-- CHECK-NEXT: t.vhd:409..416: error[DT0365]: port o is of mode out: only a port of mode in can be associated with an expression, so its actual must be a static signal name or open (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:489..493: error[DT0365]: this name of signal v is not static, as n is a signal: the actual of port o of mode out must be a static signal name (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:574..579: error[DT0365]: port l is of mode linkage: only a port of mode in can be associated with an expression, so its actual must be a static signal name or open (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:660..666: error[DT0365]: port w is of mode out: only a port of mode in can be associated with an expression, so its actual must be a static signal name or open (LRM 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (i : in bit; o : out bit; l : linkage bit; w : out bit_vector(0 to 1));
end;
architecture a of sub is
begin
end;

entity e is
end;
architecture a of e is
  constant c : bit := '0';
  signal s, t : bit;
  signal v : bit_vector(0 to 3);
  signal n : integer := 0;
begin
  u1 : entity work.sub port map (i => s, o => c, l => s, w => v(0 to 1));
  u2 : entity work.sub port map (i => s, o => s and t, l => s, w => v(0 to 1));
  u3 : entity work.sub port map (i => s, o => v(n), l => s, w => v(0 to 1));
  u4 : entity work.sub port map (i => s, o => s, l => not s, w => v(0 to 1));
  u5 : entity work.sub port map (i => s, o => s, l => t, w => (s, t));
end;
