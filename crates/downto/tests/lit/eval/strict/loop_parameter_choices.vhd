-- Choices for the parameter of a loop that give the values of its locally
-- static range and no other are accepted, though LRM 10.9 and 10.10 ask
-- for each value of its type: the deviation DT0918.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   type work.e(a).state = range idle to run
-- CHECK-NEXT:   subtype work.e(a).small = range 0 to 3
-- CHECK-NEXT:   constant work.e(a).process#1.last = 3
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end entity;
architecture a of e is
  type state is (idle, load, run);
  subtype small is integer range 0 to 3;
begin
  process
    constant last : natural := 3;
    variable v : natural;
  begin
    for k in 0 to last loop
      case k is
        when 0 | 1 | 2 | 3 => v := 1;
      end case;
      case (k) is
        when small => v := 1;
      end case;
    end loop;
    for k in 3 downto 1 loop
      with k select v := 1 when 1 to 2, 2 when 3;
    end loop;
    for k in small loop
      case k is
        when 0 to 3 => v := 1;
      end case;
    end loop;
    for k in idle to load loop
      case k is
        when idle | load => v := 1;
      end case;
    end loop;
    for k in std_ulogic range '0' to '1' loop
      case? k is
        when 'L' | '1' => v := 1;
      end case?;
    end loop;
    wait;
  end process;
end architecture;
