-- An index expression of a static signal name is static (LRM 8.1, 9.4):
-- not a parameter or a constant of a subprogram, elaborated at each call
-- (LRM 14.6), not a call of an impure function, and not 'EVENT (LRM
-- 9.4.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:298..302: error[DT0340]: this name of signal x is not static, as i is a constant parameter elaborated at each call of its subprogram: only static signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:316..320: error[DT0340]: this name of signal x is not static, as j is a constant elaborated at each call of its subprogram: only static signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:382..389: error[DT0340]: this name of signal s is not static, as pick is an impure function: only static signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:403..426: error[DT0340]: this name of signal s is not static, as 'event is not a static attribute: only static signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit_vector(0 to 7);
  signal t : bit;
  impure function pick return natural is
  begin
    return 2;
  end function;
  procedure watch_at(signal x : in bit_vector; i : natural) is
    constant j : natural := i + 1;
  begin
    wait on x(i);
    wait on x(j);
  end procedure;
begin
  p : process is
  begin
    wait on s(pick);
    wait on s(boolean'pos(t'event));
  end process p;
end architecture a;
