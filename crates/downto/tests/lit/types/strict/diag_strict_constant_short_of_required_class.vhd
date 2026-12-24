-- The reason a strict report gives for a constant names the class the
-- place requires. The default of an interface object need only be static
-- (LRM 6.5.2, 9.4), and read literally kq is not static at all, as its
-- initial value is a qualified expression with a type mark that is not
-- fully constrained (LRM 9.4.2 i, 9.4.3 e, n): kq is a constant that is
-- not static. A case choice must be locally static (LRM 10.9), so there kq
-- stays a constant that is not locally static.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: parameter work.w2.p.x : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:96..98: error[DT0903]: the default expression of an interface object is static only because a qualified expression or a conversion with a type mark that is not fully constrained counts as static by its operand, as kq is a constant that is not static; read literally, LRM 9.4.2 i, j and 9.4.3 n, o make it not static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:269..271: error[DT0903]: this choice is locally static only because a qualified expression or a conversion with a type mark that is not fully constrained counts as static by its operand, as kq is a constant that is not locally static; read literally, LRM 9.4.2 i, j and 9.4.3 n, o make it not static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package w2 is
  constant kq : bit_vector := bit_vector'("10");
  procedure p (x : bit_vector := kq);
end package;
use work.w2.all;
entity e is end;
architecture a of e is
begin
  process
    variable n : bit_vector(1 downto 0) := "00";
  begin
    case n is
      when kq => null;
      when others => null;
    end case;
    wait;
  end process;
end;
