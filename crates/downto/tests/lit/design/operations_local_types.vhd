-- The operations of a type are declared with it, also in a generate statement
-- or a subprogram: the operands say which type it is (DS-3, DS-11, LRM 5.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type {{[0-9]+}}: work.top(rtl).<unlabelled 0>.count[].step range 0 to 100
-- CHECK: call subprogram 0()
-- CHECK: t <= (k < l) : type {{[0-9]+}}
-- CHECK: t <= (k < l) : type {{[0-9]+}}
-- CHECK: subprogram 0: procedure work.top(rtl).<unlabelled 0>.count[] in process 0
-- CHECK: s := maximum(s, (s + 1)) : type {{[0-9]+}}
-- FILE: t.vhd
entity top is
  port (n : in integer);
end entity;
architecture rtl of top is
begin
  g : for i in 0 to 1 generate
    type kind is (p, q);
    type kinds is array (0 to i) of kind;
    signal k, l : kinds;
    signal t : boolean;
  begin
    t <= k < l;
  end generate;
  process
    procedure count is
      type step is range 0 to 100;
      variable s : step := 1;
    begin
      s := maximum(s, s + 1);
    end procedure;
  begin
    count;
    wait;
  end process;
end architecture;
