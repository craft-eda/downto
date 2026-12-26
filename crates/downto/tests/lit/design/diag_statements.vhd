-- A statement with an error is unknown for that error, and those beside it
-- are not (DS-12): one with a name that denotes nothing, a target of the
-- wrong class, a return statement in a process (LRM 10.13), a next or exit
-- statement of no loop around it (LRM 10.11, 10.12), a call of a function,
-- and the head of an if, case or loop statement. Where one part of a
-- compound statement is unknown the others are there.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: the value of constant bad: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 1: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 2: what the statement does: error, DT0335 at t.vhd:{{[0-9.]+}}: q is a signal: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NEXT: unknown 3: what the assignment does: error, DT0335 at t.vhd:{{[0-9.]+}}: v is a variable: the target of a signal assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NEXT: unknown 4: what the statement does: error, DT0339 at t.vhd:{{[0-9.]+}}: a return statement is allowed only within a function or procedure body (LRM 10.13)
-- CHECK-NEXT: unknown 5: what the statement does: error, DT0218 at t.vhd:{{[0-9.]+}}: a next statement must be inside a loop
-- CHECK-NEXT: unknown 6: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: no loop labelled elsewhere encloses this statement
-- CHECK-NEXT: unknown 7: what the statement does: error, DT0218 at t.vhd:{{[0-9.]+}}: f denotes function f, not a procedure
-- CHECK-NEXT: unknown 8: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 9: what the statement does: error, DT0338 at t.vhd:{{[0-9.]+}}: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: unknown 10: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 11: a condition of the if statement: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch5 is not declared
-- CHECK-NEXT: unknown 12: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch6 is not declared
-- CHECK-NEXT: unknown 13: what a choice of the case statement stands for: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch7 is not declared
-- CHECK-NEXT: unknown 14: how often the loop runs: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch8 is not declared
-- CHECK-NEXT: unknown 15: the condition of the loop: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch9 is not declared
-- CHECK-NEXT: unknown 16: the delay: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch10 is not declared
-- CHECK-NEXT: unknown 17: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch11 is not declared
-- CHECK-NEXT: unknown 18: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch12 is not declared
-- CHECK-NEXT: unknown 19: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch13 is not declared
-- CHECK-NEXT: unknown 20: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch14 is not declared
-- CHECK-NEXT: unknown 21: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: no loop labelled other encloses this statement
-- CHECK-NEXT: unknown 22: a name of the sensitivity list: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch15 is not declared
-- CHECK-NEXT: unknown 23: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: v is not declared
-- CHECK-NEXT: unknown 24: what the call does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch16 is not declared
-- CHECK-NEXT: unknown 25: what the assertion does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch17 is not declared
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: port n : in type 1, unresolved at
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: process p in block 0: process on list clk at
-- CHECK-NEXT: variable v : type 0 at
-- CHECK-NEXT: variable i : type 2 at
-- CHECK-NEXT: constant bad : type 2 = unknown 0 at
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: v := '1'
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: unknown 3
-- CHECK-NEXT: i := bad
-- CHECK-NEXT: unknown 4
-- CHECK-NEXT: unknown 5
-- CHECK-NEXT: unknown 6
-- CHECK-NEXT: unknown 7
-- CHECK-NEXT: unknown 8
-- CHECK-NEXT: unknown 9
-- CHECK-NEXT: unknown 10
-- CHECK-NEXT: if unknown 11
-- CHECK-NEXT: v := '0'
-- CHECK-NEXT: elsif (clk = '1') : type 4
-- CHECK-NEXT: unknown 12
-- CHECK-NEXT: unknown 13
-- CHECK-NEXT: unknown 14
-- CHECK-NEXT: while unknown 15 loop
-- CHECK-NEXT: exit 0
-- CHECK-NEXT: q <= '1' after unknown 16
-- CHECK-NEXT: unknown 17
-- CHECK-NEXT: unknown 18
-- CHECK-NEXT: unknown 19
-- CHECK-NEXT: unknown 20
-- CHECK-NEXT: lone: for k : type 5 in 0 to 1 loop at
-- CHECK-NEXT: unknown 21
-- CHECK-NEXT: process in block 0: process on list unknown 22, clk at
-- CHECK-NEXT: unknown 23
-- CHECK-NEXT: process in block 0: call on unknown 24 at
-- CHECK-NEXT: unknown 24
-- CHECK-NEXT: process in block 0: assertion on unknown 25 at
-- CHECK-NEXT: unknown 25
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch1 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch2 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0335]: q is a signal: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0335]: v is a variable: the target of a signal assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0339]: a return statement is allowed only within a function or procedure body (LRM 10.13)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0218]: a next statement must be inside a loop
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: no loop labelled elsewhere encloses this statement
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0218]: f denotes function f, not a procedure
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0315]: no visible procedure f accepts bit
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch3 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0338]: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch4 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch5 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch6 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch7 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch8 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch9 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch10 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch11 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch12 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0338]: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch13 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch14 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: no loop labelled other encloses this statement
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch15 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: v is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch16 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch17 is not declared
-- FILE: t.vhd
entity top is
  port (clk : in bit; n : in natural);
end entity;
architecture rtl of top is
  signal q : bit;
  function f(x : bit) return bit is
  begin
    return x;
  end function;
begin
  p : process (clk)
    variable v : bit;
    variable i : integer;
    constant bad : integer := nosuch1;
  begin
    v := nosuch2;
    v := '1';
    q := '1';
    v <= '1';
    i := bad;
    return;
    next;
    exit elsewhere;
    f(v);
    nosuch3(v);
    wait on v;
    assert nosuch4 report "seen";
    if nosuch5 then
      v := '0';
    elsif clk = '1' then
      v := nosuch6;
    end if;
    case n is
      when nosuch7 => v := '1';
      when others => null;
    end case;
    for k in 0 to nosuch8 loop
      v := '1';
    end loop;
    while nosuch9 loop
      exit;
    end loop;
    q <= '1' after nosuch10;
    q <= force nosuch11;
    report nosuch12;
    wait until nosuch13;
    v := '1' when nosuch14 else '0';
    lone : for k in 0 to 1 loop
      exit other;
    end loop;
  end process;
  process (nosuch15, clk)
  begin
    v := '1';
  end process;
  nosuch16(q);
  assert nosuch17;
end architecture;
