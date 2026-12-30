-- A conversion function in a port map can name its parameter, in the formal and in the
-- actual part (LRM 6.5.7.1). With anything but the name of a signal as its parameter
-- the call is an expression, which a port of mode inout does not take (LRM 6.5.6.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0365]: port io is of mode inout: only a port of mode in can be associated with an expression, so its actual must be a static signal name or open (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0365]: this name of signal v is not static, as n is a signal: the actual of port io of mode inout must be a static signal name (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0368]: port i is of mode in: a formal part may convert only a formal of mode out, inout, buffer or linkage (LRM 6.5.7.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (i : in bit; io : inout bit; o : out bit; l : linkage bit);
end entity;
architecture a of sub is
begin
end architecture;
entity e is
end entity;
architecture a of e is
  function f(x : bit) return bit is
  begin
    return not x;
  end function;
  signal s, t : bit;
  signal v : bit_vector(0 to 3);
  signal n : integer := 0;
begin
  u0 : entity work.sub
    port map (i => f(x => s), f(x => io) => f(x => t), f(x => o) => v(0), f(x => l) => f(x => v(1)));
  u1 : entity work.sub port map (i => s, io => f(x => s and t), o => open, l => t);
  u2 : entity work.sub port map (i => s, io => f(x => v(n)), o => open, l => t);
  u3 : entity work.sub port map (f(x => i) => s, io => t, o => open, l => t);
end architecture;
