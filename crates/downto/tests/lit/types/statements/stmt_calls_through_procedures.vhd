-- Procedures that recur, directly or through each other, have a summary
-- all the same (LRM 4.3): a pure function may call those that reference
-- only their own objects and its own, and a process without a sensitivity
-- list may call a procedure that waits through another.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure even(n : natural; variable r : out boolean);
  procedure odd(n : natural; variable r : out boolean) is
  begin
    if n = 0 then
      r := false;
    else
      even(n - 1, r);
    end if;
  end procedure;
  procedure even(n : natural; variable r : out boolean) is
  begin
    if n = 0 then
      r := true;
    else
      odd(n - 1, r);
    end if;
  end procedure;

  procedure step(n : natural) is
  begin
    if n > 0 then
      step(n - 1);
    end if;
  end procedure;

  function parity(n : natural) return boolean is
    variable r : boolean;
    procedure flip is
    begin
      r := not r;
    end procedure;
  begin
    even(n, r);
    step(n);
    flip;
    return r;
  end function;

  procedure pause is
  begin
    wait for 1 ns;
  end procedure;
  procedure later is
  begin
    pause;
  end procedure;
begin
  p : process is
  begin
    later;
  end process p;
  q : process (s) is
    variable r : boolean;
  begin
    even(4, r);
  end process q;
end architecture a;
