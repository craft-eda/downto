-- A package instance has the declarations of its uninstantiated package (LRM
-- 4.9), so a call of a subprogram of it adds the signals that the instance
-- declares, with the values of its generics (6.5.6.2), and the actual of a
-- formal generic subprogram is what a call of that executes (4.2.1, 6.5.7.2).
-- A constant of a subprogram is static where the actual of the generic it has is
-- locally static (9.4.2 b, c), and a call elaborates it otherwise (9.4.3).
-- What another instance declares is another signal. In a package that a
-- generic package declares and in a generic subprogram these are not followed.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: plain: process
-- CHECK-NEXT: sensitivity all: own(3)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: first: process
-- CHECK-NEXT: sensitivity all: own(1)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: second: process
-- CHECK-NEXT: sensitivity all: own(2)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: both: process
-- CHECK-NEXT: sensitivity all: own(1), own(2)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_constant: process
-- CHECK-NEXT: sensitivity all: own(2)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_local: process
-- CHECK-NEXT: sensitivity all: own(1)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_local_sum: process
-- CHECK-NEXT: sensitivity all: own(3)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_local_enclosed: process
-- CHECK-NEXT: sensitivity all: own(3)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_local_range: process
-- CHECK-NEXT: sensitivity all: own(1 to 3)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_variable: process
-- CHECK-NEXT: sensitivity all: own
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_global: process
-- CHECK-NEXT: sensitivity all: own
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_global_enclosed: process
-- CHECK-NEXT: sensitivity all: own
-- CHECK-NOT: (
-- CHECK-NEXT: drives
-- CHECK: of_global_sum: process
-- CHECK-NEXT: sensitivity all: own
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_global_range: process
-- CHECK-NEXT: sensitivity all: own
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: actual_1: process
-- CHECK-NEXT: sensitivity all: own(5), s(5)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: actual_2: process
-- CHECK-NEXT: sensitivity all: own(5), s(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: predefined: process
-- CHECK-NEXT: sensitivity all: own(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_procedure: process
-- CHECK-NEXT: sensitivity all: t, s(1)
-- CHECK-NOT: ,
-- CHECK-NEXT: variable v
-- CHECK: of_other_instance: process
-- CHECK-NEXT: sensitivity all: t, s(1)
-- CHECK-NOT: ,
-- CHECK-NEXT: variable v
-- CHECK: recursive: process
-- CHECK-NEXT: sensitivity all: own(2), s(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: in_package: process
-- CHECK-NEXT: sensitivity all: ns(1), own(3)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_alias: process
-- CHECK-NEXT: sensitivity all: own(5), s(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_block: process
-- CHECK-NEXT: sensitivity all: s(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_inner: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_subprogram: process
-- CHECK-NEXT: sensitivity all: own(3), ?
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_process: process
-- CHECK-NEXT: sensitivity all: own(1), ?
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK-NOT: sensitivity
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (n : integer := 1;
           impure function im (x : bit) return bit is <>;
           impure function op (x, y : bit) return bit;
           procedure pp (signal x : in bit_vector; variable y : out bit));
  signal own : bit_vector(0 to 7);
  package nest is
    signal ns : bit_vector(0 to 7);
    impure function f return bit;
  end package;
  impure function lit return bit;
  impure function gen return bit;
  impure function con return bit;
  impure function loc return bit;
  impure function sum return bit;
  function same (x : integer) return integer;
  impure function enc return bit;
  impure function ran return bit_vector;
  impure function var return bit;
  impure function call_im return bit;
  impure function call_op return bit;
  procedure call_pp (signal x : in bit_vector; variable y : out bit);
  impure function rec (d : natural) return bit;
end package;
package body gp is
  constant c : integer := n + 1;
  package body nest is
    impure function f return bit is
    begin
      return ns(n) xor own(n + 2);
    end function;
  end package body;
  impure function lit return bit is begin return own(3); end function;
  impure function gen return bit is begin return own(n); end function;
  impure function con return bit is begin return own(c); end function;
  impure function loc return bit is
    constant k : integer := n;
  begin
    return own(k);
  end function;
  impure function sum return bit is
    constant k : integer := 2;
  begin
    return own(k + n);
  end function;
  function same (x : integer) return integer is
  begin
    return x;
  end function;
  impure function enc return bit is
    constant k : integer := n + 1;
  begin
    return own(same((k)) + 1);
  end function;
  impure function ran return bit_vector is
    constant k : integer := 2;
    subtype ir is integer range 1 to k + n;
  begin
    return own(ir);
  end function;
  impure function var return bit is
    variable k : integer := n;
  begin
    return own(k);
  end function;
  impure function call_im return bit is begin return im(own(5)); end function;
  impure function call_op return bit is begin return op(own(6), '1'); end function;
  procedure call_pp (signal x : in bit_vector; variable y : out bit) is
  begin
    pp(x, y);
  end procedure;
  impure function rec (d : natural) return bit is
  begin
    if d = 0 then
      return own(n);
    end if;
    return rec(d - 1) xor im('0');
  end function;
end package body;
package gs is
  generic (n : integer);
  signal own : bit_vector(0 to 7);
  impure function gen return bit;
end package;
package body gs is
  impure function gen return bit is begin return own(n); end function;
end package body;
package around is
  generic (k : integer);
  package inn is new work.gs generic map (n => k);
end package;
entity e is
  generic (g : integer := 4);
end entity;
architecture x of e is
  signal s, t : bit_vector(0 to 7);
  signal o : bit_vector(0 to 31);
  impure function im (x : bit) return bit is begin return s(5); end function;
  impure function im2 (x : bit) return bit is begin return s(6); end function;
  procedure pp (signal x : in bit_vector; variable y : out bit) is
  begin
    y := x(2) xor s(1);
  end procedure;
  package p1 is new work.gp generic map (n => 1, op => "xor", pp => pp);
  package p2 is new work.gp generic map (n => 2, im => im2, op => "and", pp => pp);
  package p3 is new work.gp generic map (n => 4, op => "or", pp => p2.call_pp);
  package p4 is new work.gp generic map (n => g, op => "or", pp => pp);
  package lo is
    generic (n : integer);
    impure function f return bit;
  end package;
  package body lo is
    impure function f return bit is begin return s(n); end function;
  end package body;
  package l1 is new lo generic map (n => 6);
  package a1 is new work.around generic map (k => 3);
  alias al is p2.call_im [return bit];
  impure function gf generic (n : integer) return bit is
  begin
    return p1.lit xor s(n);
  end function;
  function g3 is new gf generic map (n => 3);
begin
  plain : process (all) begin o(0) <= p1.lit; end process;
  first : process (all) begin o(1) <= p1.gen; end process;
  second : process (all) begin o(2) <= p2.gen; end process;
  both : process (all) begin o(3) <= p1.gen xor p2.gen; end process;
  by_constant : process (all) begin o(4) <= p1.con; end process;
  by_local : process (all) begin o(5) <= p1.loc; end process;
  by_local_sum : process (all) begin o(18) <= p1.sum; end process;
  by_local_enclosed : process (all) begin o(31) <= p1.enc; end process;
  by_local_range : process (all) begin o(19) <= xor p1.ran; end process;
  by_variable : process (all) begin o(20) <= p1.var; end process;
  of_global : process (all) begin o(21) <= p4.loc; end process;
  of_global_enclosed : process (all) begin o(30) <= p4.enc; end process;
  of_global_sum : process (all) begin o(22) <= p4.sum; end process;
  of_global_range : process (all) begin o(23) <= xor p4.ran; end process;
  actual_1 : process (all) begin o(6) <= p1.call_im; end process;
  actual_2 : process (all) begin o(7) <= p2.call_im; end process;
  predefined : process (all) begin o(8) <= p1.call_op; end process;
  of_procedure : process (all)
    variable v : bit;
  begin
    p1.call_pp(t, v);
    o(9) <= v;
  end process;
  of_other_instance : process (all)
    variable v : bit;
  begin
    p3.call_pp(t, v);
    o(10) <= v;
  end process;
  recursive : process (all) begin o(11) <= p2.rec(3); end process;
  in_package : process (all) begin o(12) <= p1.nest.f; end process;
  by_alias : process (all) begin o(13) <= al; end process;
  of_block : process (all) begin o(14) <= l1.f; end process;
  of_inner : process (all) begin o(15) <= a1.inn.gen; end process;
  of_subprogram : process (all) begin o(16) <= g3; end process;
  of_process : process (all)
    package li is new work.gs generic map (n => 3);
  begin
    o(17) <= p1.gen xor li.gen;
  end process;
end architecture;
