-- A subprogram decorated with FOREIGN of package STANDARD is implemented outside VHDL,
-- so its declaration needs no body (LRM 4.3, 16.3, 20.2.4), in any declarative part: of
-- the overloads of a name those that the specification names (LRM 4.5.3, 7.2).
-- rule_diag_foreign_subprogram_needs_a_body.vhd is the twin.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: 736..745 in_entity -> work.e.in_entity@procedure
-- CHECK: 1106..1107 k -> work.e(rtl).k@function
-- CHECK: 217..218 g -> work.p.g@procedure
-- CHECK: 345..346 m -> work.p.t.m@function
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  function f(x : bit) return integer;
  procedure g(x : integer);
  attribute foreign of f [integer return integer] : function is "lib f";
  attribute foreign of g : procedure is "lib g";
  type t is protected
    impure function m return integer;
    procedure n;
    attribute foreign of m : function is "lib m";
  end protected;
end package;
package body p is
  function f(x : bit) return integer is begin return 1; end function;
  type t is protected body
    procedure n is begin end procedure;
  end protected body;
  procedure own(x : integer);
  attribute foreign of all : procedure is "lib own";
end package body;
entity e is
  procedure in_entity;
  attribute foreign of in_entity : procedure is "lib entity";
end entity;
architecture rtl of e is
  subtype small is integer range 0 to 3;
  signal s : small;
  procedure h(x : integer);
  procedure h(x : bit);
  attribute foreign of h [small] : procedure is "lib h";
  attribute foreign of others : procedure is "lib others";
  function k(x : integer) return integer;
  attribute foreign of k [s'subtype return integer] : function is "lib k";
begin
end architecture;
