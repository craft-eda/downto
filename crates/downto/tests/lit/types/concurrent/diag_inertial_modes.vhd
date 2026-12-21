-- inertial stands only before the actual of a port of mode in, and a port
-- of mode out takes no function call (LRM 6.5.7.1, 6.5.6.3). NVC 1.23.1
-- rejects all four; GHDL 6.1.0 does not parse inertial in an association.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:445..447: error[DT0365]: port io is of mode inout: only a port of mode in can be associated with an expression, inertial or not (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:464..466: error[DT0365]: port bu is of mode buffer: only a port of mode in can be associated with an expression, inertial or not (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:483..485: error[DT0365]: port li is of mode linkage: only a port of mode in can be associated with an expression, inertial or not (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:492..497: error[DT0365]: port o is of mode out: only a port of mode in can be associated with an expression, so its actual must be a static signal name or open (LRM 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (io : inout bit; bu : buffer bit; li : linkage bit; o : out bit);
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
  signal s1, s2, s3, s4 : bit;
  function f (x : bit) return bit is
  begin
    return not x;
  end function;
begin
  -- inertial for formals of modes inout, buffer and linkage, and a
  -- function call for a formal of mode out.
  u1 : entity work.sub port map (io => inertial s1, bu => inertial s2, li => inertial s3, o => f(s4));
end;
