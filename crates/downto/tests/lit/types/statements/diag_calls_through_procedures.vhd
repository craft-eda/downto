-- A process or subprogram is a parent of every procedure it calls, directly
-- or through other procedures (LRM 4.3): a function, or a process with a
-- sensitivity list, is a parent of no procedure that waits (LRM 10.2,
-- 11.3), also through mutual recursion, and a pure function is a parent of
-- no procedure that references a signal or variable declared outside both,
-- a shared variable or an impure function (LRM 4.3), also when the
-- procedure's body is in a package body in another file.
-- RUN: not downto types pk.vhd pkb.vhd t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:481..490: error[DT0342]: procedure relay, through procedure note_level, references level, a signal declared outside this pure function, which cannot call it (LRM 4.3)
-- CHECK-NEXT: t.vhd:569..575: error[DT0342]: procedure count references the shared variable hits, so a pure function cannot call it (LRM 4.3)
-- CHECK-NEXT: t.vhd:677..686: error[DT0342]: procedure stamp calls the impure function clock, so a pure function cannot call it (LRM 4.3)
-- CHECK-NEXT: t.vhd:788..798: error[DT0338]: procedure settle, through procedure deep, contains a wait statement, which cannot be executed in a function (LRM 10.2)
-- CHECK-NEXT: t.vhd:868..876: error[DT0338]: procedure ping, through procedure pong, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:881..891: error[DT0338]: procedure settle, through procedure deep, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- FILE: pk.vhd
package pk is
  type counter is protected
    procedure incr;
  end protected counter;
  signal level : bit;
  procedure settle(signal s : in bit);
  procedure note_level(variable v : out bit);
  procedure count;
  procedure stamp(variable t : out time);
end package pk;
-- FILE: pkb.vhd
package body pk is
  type counter is protected body
    variable n : natural := 0;
    procedure incr is
    begin
      n := n + 1;
    end procedure;
  end protected body counter;
  shared variable hits : counter;

  procedure deep(signal s : in bit) is
  begin
    wait on s;
  end procedure;

  procedure settle(signal s : in bit) is
  begin
    deep(s);
  end procedure;

  procedure note_level(variable v : out bit) is
  begin
    v := level;
  end procedure;

  procedure count is
  begin
    hits.incr;
  end procedure;

  impure function clock return time is
  begin
    return now;
  end function;

  procedure stamp(variable t : out time) is
  begin
    t := clock;
  end procedure;
end package body pk;
-- FILE: t.vhd
use work.pk.all;

entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure ping(n : natural);
  procedure pong(n : natural) is
  begin
    if n > 0 then
      ping(n - 1);
    else
      wait for 1 ns;
    end if;
  end procedure;
  procedure ping(n : natural) is
  begin
    pong(n);
  end procedure;

  procedure relay(variable v : out bit) is
  begin
    note_level(v);
  end procedure;

  function sample return bit is
    variable v : bit;
  begin
    relay(v);
    return v;
  end function;

  function tally return integer is
  begin
    count;
    return 0;
  end function;

  function when_now return time is
    variable t : time;
  begin
    stamp(t);
    return t;
  end function;

  function waits_inside(signal x : bit) return integer is
  begin
    settle(x);
    return 0;
  end function;
begin
  p : process (s) is
  begin
    ping(3);
    settle(s);
  end process p;
end architecture a;
