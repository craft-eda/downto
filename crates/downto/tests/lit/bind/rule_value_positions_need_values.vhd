-- A name in a value position must denote a value: not a type, a package, a
-- label or a procedure; a procedure call statement must name a procedure
-- (LRM 9.1, 10.7). Conversions, qualified expressions, attributes of types,
-- expanded names through a package and function calls stay legal.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:441..447: error[DT0218]: mode_t denotes type mode_t, not a value
-- CHECK-NEXT: e.vhd:453..459: error[DT0218]: parity denotes function parity, not a procedure
-- CHECK-NEXT: e.vhd:473..482: error[DT0218]: shift_out denotes procedure shift_out, not a function, an object or a type
-- CHECK-NEXT: e.vhd:504..512: error[DT0218]: defaults denotes package work.defaults, not a value
-- CHECK-NEXT: e.vhd:526..531: error[DT0218]: track denotes label track, not a value
-- CHECK-NOT: error
-- FILE: e.vhd
package defaults is
  constant width : natural := 4;
end package;
entity wk is
end entity;
architecture a of wk is
  type mode_t is (idle, run);
  signal current : mode_t;
  signal n : natural;
  function parity(x : natural) return bit is
  begin
    return '0';
  end function;
  procedure shift_out(x : natural; signal y : out bit) is
  begin
    y <= '1';
  end procedure;
  signal b : bit;
begin
  track : process
  begin
    current <= mode_t;
    parity(n);
    b <= shift_out(n, b);
    n <= work.defaults;
    wait on track;
  end process;
  ok : process
  begin
    current <= mode_t'(idle);
    current <= mode_t'high;
    n <= natural(n) + work.defaults.width;
    b <= parity(n);
    shift_out(n, b);
    wait on b, n;
  end process;
end architecture;
