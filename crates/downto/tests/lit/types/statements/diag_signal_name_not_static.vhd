-- A sensitivity list and the actual of a signal parameter are static signal
-- names (LRM 10.2, 4.2.2.3, 8.1): no index expression of them names a
-- variable, a signal or a loop parameter (LRM 9.4.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:290..294: error[DT0340]: this name of signal s is not static, as v is a variable: only static signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:306..310: error[DT0341]: this name of signal s is not static, as i is a signal: the actual for signal parameter x must be a static signal name (LRM 4.2.2.3)
-- CHECK-NEXT: t.vhd:352..356: error[DT0340]: this name of signal s is not static, as k is a loop parameter: only static signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit_vector(0 to 7);
  signal i : integer range 0 to 7 := 0;
  procedure watch(signal x : in bit) is
  begin
    wait on x;
  end procedure;
begin
  p : process is
    variable v : integer range 0 to 7 := 0;
  begin
    wait on s(v);
    watch(s(i));
    for k in 0 to 7 loop
      wait on s(k);
    end loop;
  end process p;
end architecture a;
