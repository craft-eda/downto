-- Exit and next statements must be inside a loop, and a loop label they name
-- must enclose them within the same body: a subprogram called from inside a
-- loop is not inside it (LRM 10.11, 10.12).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:138..143: error[DT0218]: outer denotes a loop that does not enclose this statement
-- CHECK-NEXT: e.vhd:248..252: error[DT0218]: an exit statement must be inside a loop
-- CHECK-NEXT: e.vhd:258..262: error[DT0218]: a next statement must be inside a loop
-- CHECK-NOT: error
-- FILE: e.vhd
entity ex is
end entity;
architecture a of ex is
begin
  p : process
    variable n : natural;
    procedure step is
    begin
      exit outer;
    end procedure;
  begin
    outer : loop
      step;
      exit outer when n = 3;
    end loop;
    exit;
    next;
    inner : for i in 0 to 3 loop
      next when i = 1;
      exit inner;
    end loop;
    wait;
  end process;
end architecture;
