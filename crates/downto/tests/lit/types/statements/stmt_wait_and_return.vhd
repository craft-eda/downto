-- A wait statement in a process without a sensitivity list and in a
-- procedure, also one declared in a function and never called; a return
-- statement without an expression in a procedure and with one in a
-- function (LRM 10.2, 10.13, 11.3).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s : bit;
  procedure pause is
  begin
    wait for 1 ns;
    return;
  end procedure;
  function f (x : integer) return integer is
    procedure nested is begin wait for 1 ns; end procedure;
  begin
    if x > 0 then
      return x;
    end if;
    return 0;
  end function;
begin
  process
  begin
    wait on s until s = '1' for 1 ns;
    pause;
    wait;
  end process;
  process (s)
  begin
    null;
  end process;
end;
