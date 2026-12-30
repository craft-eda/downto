-- A wait statement without a sensitivity clause waits on the longest static
-- prefix of each signal name in its condition (LRM 10.2, 8.1). A constant that
-- the procedure declares is static in it where it is locally static (9.4.2 b),
-- as by a user-defined attribute (9.4.2 h) or by a generic that is mapped to a
-- locally static value in the header of its package or in an instance of that
-- (9.4.2 c, 4.9). Otherwise the call elaborates it, so it is not static, and nor
-- is a subtype whose bounds have it (9.4.3, 14.6).
-- RUN: downto design --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: wait on v(k) until
-- CHECK: wait on v until (v(k)
-- CHECK: wait on v until (v(1 to 3)
-- CHECK: wait on own(k) until
-- CHECK: wait on own until (own(k)
-- CHECK: wait on own(1) until
-- CHECK: wait on own until (own(1)
-- CHECK-NOT: wait on
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (n : integer);
  signal own : bit_vector(0 to 7);
  procedure w;
end package;
package body gp is
  procedure w is
    constant k : integer := n;
  begin
    wait until own(k) = '1';
  end procedure;
end package body;
entity e is
  generic (g : natural := 1);
end entity;
architecture x of e is
  signal v : bit_vector(0 to 7);
  attribute ua : integer;
  attribute ub : integer;
  attribute ua of v : signal is 3;
  attribute ub of v : signal is g;
  constant c : integer := 5;
  package pm is
    generic (m, n : integer);
    generic map (m => c, n => g);
    signal own : bit_vector(0 to 7);
    procedure w;
    procedure w_global;
  end package;
  package body pm is
    procedure w is
      constant k : integer := m;
    begin
      wait until own(k) = '1';
    end procedure;
    procedure w_global is
      constant k : integer := n;
    begin
      wait until own(k) = '1';
    end procedure;
  end package body;
  package p1 is new work.gp generic map (n => 1);
  package p2 is new work.gp generic map (n => g);
begin
  p : process
    procedure by_attribute is
      constant k : integer := v'ua;
    begin
      wait until v(k) = '1';
    end procedure;
    procedure by_global_attribute is
      constant k : integer := v'ub;
    begin
      wait until v(k) = '1';
    end procedure;
    procedure by_subtype is
      constant k : natural := 2;
      subtype ir is natural range 1 to k + g;
    begin
      wait until v(ir) = "000";
    end procedure;
  begin
    by_attribute;
    by_global_attribute;
    by_subtype;
    pm.w;
    pm.w_global;
    p1.w;
    p2.w;
    wait;
  end process;
end architecture;
