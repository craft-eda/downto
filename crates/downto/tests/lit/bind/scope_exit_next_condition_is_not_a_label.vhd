-- Exit and next take an optional loop label, then an optional condition after
-- `when`; a condition that is a simple name, selected name, function call or
-- parenthesised name denotes a value, never the label (LRM 10.11, 10.12).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type rec is record
    done : boolean;
  end record;
  function f(x : integer) return boolean is
  begin
    return x > 2;
  end function;
begin
  process
    variable done : boolean;
    variable r : rec;
    variable n : integer;
  begin
    outer : loop
      inner : loop
        exit;
        exit inner;
        exit when done;
        exit inner when done;
        exit outer when r.done;
        exit when f(n);
        exit when (done);
        next;
        next outer;
        next when done;
        next inner when done;
        next outer when r.done;
        next when f(n);
        next when (done);
      end loop inner;
    end loop outer;
    wait;
  end process;
end architecture;
