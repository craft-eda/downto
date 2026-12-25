-- In strict mode the choices for the parameter of a loop give each value of
-- the base type of its range (LRM 10.9, 10.10), by others, by ranges, or
-- because the range is the whole type.
-- RUN: downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   type work.e(a).state = range idle to run
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  type state is (idle, load, run);
begin
  process
    variable v : natural;
  begin
    for k in 0 to 3 loop
      case k is
        when 0 to 3 => v := 1;
        when others => v := 2;
      end case;
      case k is
        when integer'low to 1 => v := 1;
        when 2 to integer'high => v := 2;
      end case;
    end loop;
    for k in state loop
      case k is
        when idle | load | run => v := 1;
      end case;
    end loop;
    wait;
  end process;
end architecture;
