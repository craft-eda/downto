-- The formals of a component of a package instance have the types and bounds
-- of the instance (LRM 4.9), also where an alias in the instance or outside
-- it names the component (LRM 6.6.1).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: signal v4 : bit_vector(3 downto 0)
-- CHECK-NEXT: signal v5 : bit_vector(4 downto 0)
-- CHECK-NEXT: signal n : integer
-- CHECK-NEXT: signal bo : boolean
-- CHECK-NEXT: u1: unbound [component c]
-- CHECK-NEXT: u2: unbound [component c]
-- CHECK-NEXT: u3: unbound [component c]
-- CHECK-NEXT: w1: unbound [component c]
-- CHECK-NEXT: w2: unbound [component c]
-- CHECK-NEXT: w3: unbound [component c]
-- CHECK: error[DT0302]: expression of type boolean where type integer is required
-- CHECK: warning[DT0437]: port p has fewer elements than its actual: 4 elements in the port and 5 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:w1)
-- CHECK: error[DT0302]: expression of type boolean where type integer is required
-- CHECK: error[DT0302]: expression of type boolean where type integer is required
-- CHECK: warning[DT0437]: port p has fewer elements than its actual: 4 elements in the port and 5 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:w2)
-- CHECK: error[DT0302]: expression of type boolean where type integer is required
-- CHECK: error[DT0302]: expression of type boolean where type integer is required
-- CHECK: warning[DT0437]: port p has fewer elements than its actual: 4 elements in the port and 5 in its actual; index 0 of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:w3)
-- CHECK: error[DT0302]: expression of type boolean where type integer is required
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package g is
  generic (type t; w : natural);
  subtype s is bit_vector(w - 1 downto 0);
  component c is
    generic (d : t);
    port (p : in s; q : in t);
  end component;
  alias a is c;
end package;
package i is new work.g generic map (t => integer, w => 4);
package names is
  alias b is work.i.a;
end package;
entity top is end entity;
architecture x of top is
  signal v4 : bit_vector(3 downto 0);
  signal v5 : bit_vector(4 downto 0);
  signal n : integer;
  signal bo : boolean;
begin
  u1 : work.i.c generic map (d => 1) port map (p => v4, q => n);
  u2 : work.i.a generic map (d => 1) port map (p => v4, q => n);
  u3 : work.names.b generic map (d => 1) port map (p => v4, q => n);
  w1 : work.i.c generic map (d => true) port map (p => v5, q => bo);
  w2 : work.i.a generic map (d => true) port map (p => v5, q => bo);
  w3 : work.names.b generic map (d => true) port map (p => v5, q => bo);
end architecture;
