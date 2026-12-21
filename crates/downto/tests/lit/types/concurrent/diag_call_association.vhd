-- In a subprogram call, inertial is not allowed (LRM 6.5.7.1), and open
-- leaves a parameter without an actual, so it fits only a parameter with a
-- default (LRM 9.3.4, 10.7). NVC 1.23.1 rejects all four; GHDL 6.1.0 does
-- not parse inertial in a call.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:382..383: error[DT0368]: inertial may appear only in a port map (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:425..426: error[DT0368]: inertial may appear only in a port map (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:506..513: error[DT0368]: parameter x has no default, so its actual cannot be open (LRM 9.3.4, 10.7)
-- CHECK-NEXT: t.vhd:555..556: error[DT0368]: parameter x has no default, so its actual cannot be open (LRM 9.3.4, 10.7)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (i : in bit);
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
  signal s, t : bit;
  procedure pr (signal x : in bit; y : in bit := '0') is
  begin
  end procedure;
  function f (x : bit; y : bit := '0') return bit is
  begin
    return x;
  end function;
begin
  -- inertial in a call, concurrent and sequential.
  pr(inertial s);
  process
  begin
    pr(x => inertial s);
    wait;
  end process;
  -- open for a parameter without a default.
  t <= f(open);
  u1 : entity work.sub port map (i => f(x => open));
end;
