-- Exit and next take an optional loop label, then an optional condition after
-- `when`; a condition that is a bare name is never the label (LRM 10.11, 10.12).
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: body process
-- CHECK: exit
-- CHECK-NEXT: exit inner
-- CHECK-NEXT: exit when done
-- CHECK-NEXT: exit inner when done
-- CHECK-NEXT: exit outer when r.done
-- CHECK-NEXT: exit when (apply f n)
-- CHECK-NEXT: exit when (paren done)
-- CHECK-NEXT: next
-- CHECK-NEXT: next outer
-- CHECK-NEXT: next when done
-- CHECK-NEXT: next inner when done
-- CHECK-NEXT: next outer when r.done
-- CHECK-NEXT: next when (apply f n)
-- CHECK-NEXT: next when (paren done)
-- CHECK-NEXT: wait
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
