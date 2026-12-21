-- Failures inside an interpreted call are reported at the call, with a note
-- where evaluation stopped in the body: an assertion violation or report of
-- severity FAILURE (DT0407, LRM 10.3, 10.4), a function that completes
-- without a return statement (DT0409, 10.13), a value outside the subtype
-- of a variable (DT0400, 10.6.2.1) and an index outside its range (DT0406,
-- 8.4). An assertion of severity ERROR and a report of severity NOTE let
-- execution continue (10.3, 10.4): `error_continues` is 0. A call that exceeds a
-- limit of nested calls, steps or array elements is a warning (DT0408)
-- and leaves the constant deferred (`limit`). A constant of a package that
-- calls a function of the package's own body is left to elaboration
-- (`order`, 14.4.2.1), as is a constant of an architecture that calls a
-- function whose body is declared after it (`early`; `late` follows the
-- body). The ok_ constants are the clean twins. NVC 1.23.1
-- and GHDL 6.1.0 reject each bad_ constant alone; for `error_continues`, NVC
-- reports the error and continues, GHDL stops, as the note of 10.3
-- permits; for `too_early` and `early`, NVC reports an error and GHDL a
-- warning.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT:   constant work.c.ok_checked = 1
-- CHECK-NEXT:   constant work.c.bad_checked : error
-- CHECK-NEXT:   constant work.c.error_continues = 0
-- CHECK-NEXT:   constant work.c.ok_noted = 1
-- CHECK-NEXT:   constant work.c.bad_noted : error
-- CHECK-NEXT:   constant work.c.ok_falls_off = 1
-- CHECK-NEXT:   constant work.c.bad_falls_off : error
-- CHECK-NEXT:   constant work.c.ok_byte = 255
-- CHECK-NEXT:   constant work.c.bad_byte : error
-- CHECK-NEXT:   constant work.c.ok_pick = '1'
-- CHECK-NEXT:   constant work.c.bad_pick : error
-- CHECK-NEXT:   constant work.c.deep : deferred (limit)
-- CHECK-NEXT:   constant work.c.long : deferred (limit)
-- CHECK-NEXT:   constant work.c.big : deferred (limit)
-- CHECK-NEXT:   constant work.c.ok_big = 1001
-- CHECK-NEXT: work.f package t.vhd
-- CHECK-NEXT:   constant work.f.too_early : deferred (order)
-- CHECK-NEXT: work.f package body t.vhd
-- CHECK-NEXT:   subtype work.f(body).byte.b : deferred (subprogram)
-- CHECK-NEXT: work.order_e entity t.vhd
-- CHECK-NEXT: work.order_e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.order_e(a).early : deferred (order)
-- CHECK-NEXT:   constant work.order_e(a).late = 2
-- CHECK-NEXT: t.vhd:1923..1933: error[DT0407]: assertion violation of severity failure: "n must be positive", in the call of checked
-- CHECK-NEXT: t.vhd:583..641: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2063..2071: error[DT0407]: report of severity failure: "zero is unusual", in the call of noted
-- CHECK-NEXT: t.vhd:902..944: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2162..2174: error[DT0409]: function falls_off completed without a return statement, in the call of falls_off
-- CHECK-NEXT: t.vhd:2252..2261: error[DT0400]: value 256 is outside the range 0 to 255 of b, in the call of byte
-- CHECK-NEXT: t.vhd:1254..1255: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2335..2348: error[DT0406]: index 2 is outside the index range 0 to 1, in the call of pick
-- CHECK-NEXT: t.vhd:1367..1368: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2379..2389: warning[DT0408]: evaluation stopped: more than 1000 nested calls, in the call of forever
-- CHECK-NEXT: t.vhd:2420..2427: warning[DT0408]: evaluation stopped: more than 10000000 steps, in the call of spin
-- CHECK-NEXT: t.vhd:2457..2470: warning[DT0408]: evaluation stopped: more than 16777216 array elements would be created, in the call of huge
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package f is
  function checked(n : integer) return integer;
  function warned(n : integer) return integer;
  function noted(n : integer) return integer;
  function falls_off(n : integer) return integer;
  function byte(n : integer) return natural;
  function pick(v : bit_vector; i : integer) return bit;
  function forever(n : natural) return natural;
  function spin(n : natural) return natural;
  function huge(n : natural) return natural;
  constant too_early : integer := checked(1);
end package;
package body f is
  function checked(n : integer) return integer is
  begin
    assert n > 0 report "n must be positive" severity failure;
    return n;
  end function;
  function warned(n : integer) return integer is
  begin
    assert n > 0 report "n should be positive" severity error;
    return n;
  end function;
  function noted(n : integer) return integer is
  begin
    if n = 0 then
      report "zero is unusual" severity failure;
    end if;
    report "noted";
    return n;
  end function;
  function falls_off(n : integer) return integer is
  begin
    if n > 0 then
      return n;
    end if;
  end function;
  function byte(n : integer) return natural is
    subtype b is natural range 0 to 255;
    variable r : b;
  begin
    r := n;
    return r;
  end function;
  function pick(v : bit_vector; i : integer) return bit is
  begin
    return v(i);
  end function;
  function forever(n : natural) return natural is
  begin
    return forever(n + 1);
  end function;
  function spin(n : natural) return natural is
    variable i : natural := 0;
  begin
    while true loop
      i := (i + 1) mod 7;
    end loop;
    return i;
  end function;
  function huge(n : natural) return natural is
    variable v : bit_vector(0 to n);
  begin
    return v'length;
  end function;
end package body;
use work.f.all;
package c is
  constant ok_checked : integer := checked(1);
  constant bad_checked : integer := checked(0);
  constant error_continues : integer := warned(0);
  constant ok_noted : integer := noted(1);
  constant bad_noted : integer := noted(0);
  constant ok_falls_off : integer := falls_off(1);
  constant bad_falls_off : integer := falls_off(0);
  constant ok_byte : natural := byte(255);
  constant bad_byte : natural := byte(256);
  constant ok_pick : bit := pick("01", 1);
  constant bad_pick : bit := pick("01", 2);
  constant deep : natural := forever(0);
  constant long : natural := spin(0);
  constant big : natural := huge(2 ** 24);
  constant ok_big : natural := huge(1000);
end package;
entity order_e is end entity;
architecture a of order_e is
  function h(n : natural) return natural;
  constant early : natural := h(1);
  function h(n : natural) return natural is
  begin
    return n + 1;
  end function;
  constant late : natural := h(1);
begin
end architecture;
