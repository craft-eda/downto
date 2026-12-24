-- A chain of declared operators is evaluated as nested calls, each
-- evaluating the next as its left operand (LRM 9.1, 9.3.4), so the outermost
-- call is the one that is under way: a fault in any call of the chain, and a
-- report in an operand, is reported at the whole chain, and all the calls
-- share one budget of steps. `bad_fault` divides by zero in the middle call;
-- `bad_noisy` reports from the deepest operand; each call of `bad_slow` takes
-- 3,000,000 iterations, within the budget alone (`ok_slow`) and beyond it
-- together, so the constant is deferred with DT0408. The ok_ constants are
-- the clean twins.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT:   type work.c.my_int = range 0 to 1000000
-- CHECK-NEXT:   type work.c.slow_int = range 0 to 1000000
-- CHECK-NEXT: work.c package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.one = 1
-- CHECK-NEXT:   constant work.u.zero = 0
-- CHECK-NEXT:   constant work.u.ok_fault = 3
-- CHECK-NEXT:   constant work.u.bad_fault : error
-- CHECK-NEXT:   constant work.u.ok_noisy = 3
-- CHECK-NEXT:   constant work.u.bad_noisy = 3
-- CHECK-NEXT:   constant work.u.sone = 1
-- CHECK-NEXT:   constant work.u.ok_slow = 2
-- CHECK-NEXT:   constant work.u.bad_slow : deferred (limit)
-- CHECK-NEXT: t.vhd:950..966: error[DT0402]: division by zero, in the call of "+"
-- CHECK-NEXT: t.vhd:373..389: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:1000..1020: warning[DT0412]: report of severity error: "noisy", in the call of "+"
-- CHECK-NEXT: t.vhd:475..505: note: reported here
-- CHECK-NEXT: t.vhd:1055..1075: warning[DT0412]: report of severity error: "noisy", in the call of "+"
-- CHECK-NEXT: t.vhd:475..505: note: reported here
-- CHECK-NEXT: t.vhd:1190..1208: warning[DT0408]: evaluation stopped: more than 10000000 steps, in the call of "+"
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package c is
  type my_int is range 0 to 1000000;
  function "+" (l, r : my_int) return my_int;
  impure function noisy (x : my_int) return my_int;
  type slow_int is range 0 to 1000000;
  function "+" (l, r : slow_int) return slow_int;
end package;
package body c is
  function "+" (l, r : my_int) return my_int is
  begin
    return my_int(integer(l) + integer(r) + 0 * (100 / integer(r)));
  end function;
  impure function noisy (x : my_int) return my_int is
  begin
    report "noisy" severity error;
    return x;
  end function;
  function "+" (l, r : slow_int) return slow_int is
    variable n : integer := 0;
  begin
    for i in 1 to 3000000 loop
      n := n + 1;
    end loop;
    return slow_int(integer(l) + integer(r) + n - n);
  end function;
end package body;
use work.c.all;
package u is
  constant one : my_int := 1;
  constant zero : my_int := 0;
  constant ok_fault : my_int := one + one + one;
  constant bad_fault : my_int := one + zero + one;
  constant ok_noisy : my_int := one + one + noisy(1);
  constant bad_noisy : my_int := noisy(1) + one + one;
  constant sone : slow_int := 1;
  constant ok_slow : slow_int := sone + sone;
  constant bad_slow : slow_int := sone + sone + sone;
end package;
