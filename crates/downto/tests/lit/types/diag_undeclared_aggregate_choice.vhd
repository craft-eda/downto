-- A simple name as a choice of an array aggregate is an expression or a
-- subtype, so it needs a visible declaration (LRM 9.3.3.1, 12.3), as every
-- other name does: at any dimension, beside other choices, in a declaration
-- or in a statement. A name declared only later is not visible yet.
-- RUN: not downto types p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:190..195: error[DT0206]: nope1 is not declared
-- CHECK: p.vhd:244..249: error[DT0206]: nope2 is not declared
-- CHECK: p.vhd:300..305: error[DT0206]: nope3 is not declared
-- CHECK: p.vhd:376..381: error[DT0213]: later is used before its declaration
-- CHECK: p.vhd:569..574: error[DT0206]: nope5 is not declared
-- CHECK: p.vhd:605..610: error[DT0206]: nope6 is not declared
-- CHECK: p.vhd:645..650: error[DT0206]: nope7 is not declared
-- CHECK-NOT: error
-- FILE: p.vhd
entity e is end entity;
architecture a of e is
  type arr is array (0 to 3) of integer;
  type two is array (0 to 1, 0 to 1) of integer;
  constant k : integer := 0;
  constant c1 : arr := (nope1 => 1, others => 0);
  constant c2 : arr := (0 | nope2 => 1, others => 0);
  constant c3 : two := (0 => (nope3 => 1, others => 0), others => (others => 0));
  constant c4 : arr := (later => 1, others => 0);
  constant later : integer := 1;
  constant good : arr := (k => 1, later => 2, others => 0);
  signal s : arr;
begin
  process
    variable v : arr;
  begin
    v := (nope5 => 1, others => 0);
    s <= (nope6 => 1, others => 0);
    v := arr'(nope7 => 1, others => 0);
    wait;
  end process;
end architecture;
