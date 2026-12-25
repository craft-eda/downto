-- No warning is given for a statement that is never executed: after a
-- return, next or exit statement or a wait without an end, under a
-- condition that is FALSE or after one that is TRUE, for a case alternative
-- the value of the expression does not choose, in a loop with a null range,
-- behind an operand that decides a short-circuit operation (LRM 9.2.2), and
-- in a generate statement that represents no block. Only the statements at
-- index 9 may be executed.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).wide = false
-- CHECK-NEXT:   constant work.e(a).size = 8
-- CHECK-NEXT:   type work.e(a).mode = range fast to slow
-- CHECK-NEXT:   constant work.e(a).m = slow
-- CHECK-NEXT: t.vhd:411..412: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:448..449: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:697..698: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:811..812: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:836..837: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:850..851: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:988..989: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1152..1153: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1272..1273: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1449..1450: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1512..1513: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (c : in boolean);
end entity;
architecture a of e is
  constant wide : boolean := false;
  constant size : natural := 8;
  type mode is (fast, slow);
  constant m : mode := slow;
  signal s : bit_vector(size - 1 downto 0);
  signal b : boolean;
begin
  g1 : if wide generate
    s(10) <= '1';
    process begin
      s(11) <= '1';
      wait;
    end process;
  elsif size = 8 generate
    s(9) <= '1';
    process begin
      s(9) <= '0';
      wait;
      s(12) <= '1';
    end process;
  else generate
    s(13) <= '1';
  end generate;
  g2 : for i in 1 to 0 generate
    s(14) <= '1';
  end generate;
  g3 : case m generate
    when fast => s(15) <= '1';
    when slow => s(9) <= '1';
  end generate;
  b <= size > 9 and s(16) = '1';
  b <= size = 8 or s(17) = '1';
  b <= size = 8 and s(9) = '1';
  b <= c and s(9) = '1';
  s(9) <= s(18) when wide else '0';
  process
    impure function f(n : natural) return bit is
    begin
      if n = 0 then
        return s(9);
      else
        return '0';
      end if;
      return s(19);
    end function;
  begin
    if wide then
      s(20) <= '1';
    elsif size = 8 then
      s(9) <= '1';
    else
      s(21) <= '1';
    end if;
    case m is
      when fast => s(22) <= '1';
      when slow => s(9) <= '1';
    end case;
    for i in size to 7 loop
      s(23) <= '1';
    end loop;
    while wide loop
      s(24) <= '1';
    end loop;
    loop
      exit when c;
      s(9) <= '1';
      exit;
      s(25) <= '1';
    end loop;
    s(9) <= f(0);
    wait;
    s(26) <= '1';
  end process;
end architecture;
