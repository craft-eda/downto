-- The hierarchy as sorted facts (decision 0030). Three instances of one
-- design entity, two of them with equal headers, each at its own path
-- (LRM 16.2.5). Generic values: an integer, a string literal, a physical
-- value in the primary unit, and `?` for a string with a quotation mark
-- inside. Bounds: `-` for a scalar, one group per array level with the
-- ranges of one level joined by `, `, `record` for a record or array
-- elements that are records, and those of an unconstrained port from its
-- actual (5.3.2.2 e 3).
-- Each process carries its implicit label (19.4.2.3), and a driver fact
-- names the declared signal an out port of an instance reaches.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top w (1 downto 0)
-- CHECK-NEXT: bounds :top x (1 downto 0)
-- CHECK-NEXT: bounds :top y (1 downto 0)
-- CHECK-NEXT: bounds :top z (1 downto 0)
-- CHECK-NEXT: bounds :top:u0 d (1 downto 0)
-- CHECK-NEXT: bounds :top:u0 g (0 to 1, 3 downto 0)
-- CHECK-NEXT: bounds :top:u0 i -
-- CHECK-NEXT: bounds :top:u0 p record
-- CHECK-NEXT: bounds :top:u0 ps (1 to 2)record
-- CHECK-NEXT: bounds :top:u0 q (1 downto 0)
-- CHECK-NEXT: bounds :top:u1 d (1 downto 0)
-- CHECK-NEXT: bounds :top:u1 g (0 to 1, 3 downto 0)
-- CHECK-NEXT: bounds :top:u1 i -
-- CHECK-NEXT: bounds :top:u1 p record
-- CHECK-NEXT: bounds :top:u1 ps (1 to 2)record
-- CHECK-NEXT: bounds :top:u1 q (1 downto 0)
-- CHECK-NEXT: bounds :top:u2 d (1 downto 0)
-- CHECK-NEXT: bounds :top:u2 g (0 to 1, 3 downto 0)
-- CHECK-NEXT: bounds :top:u2 i -
-- CHECK-NEXT: bounds :top:u2 p record
-- CHECK-NEXT: bounds :top:u2 ps (1 to 2)record
-- CHECK-NEXT: bounds :top:u2 q (1 downto 0)
-- CHECK-NEXT: driver :top w :top:u2:_p0
-- CHECK-NEXT: driver :top y :top:u0:_p0
-- CHECK-NEXT: driver :top z :top:u1:_p0
-- CHECK-NEXT: generic :top:u0 delay 1000000 fs
-- CHECK-NEXT: generic :top:u0 name "c"
-- CHECK-NEXT: generic :top:u0 neg -3
-- CHECK-NEXT: generic :top:u0 w 2
-- CHECK-NEXT: generic :top:u1 delay 1000000 fs
-- CHECK-NEXT: generic :top:u1 name "c"
-- CHECK-NEXT: generic :top:u1 neg -3
-- CHECK-NEXT: generic :top:u1 w 2
-- CHECK-NEXT: generic :top:u2 delay 2000000000 fs
-- CHECK-NEXT: generic :top:u2 name ?
-- CHECK-NEXT: generic :top:u2 neg -3
-- CHECK-NEXT: generic :top:u2 w 2
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: instance :top:u0 cell(a)
-- CHECK-NEXT: instance :top:u1 cell(a)
-- CHECK-NEXT: instance :top:u2 cell(a)
-- CHECK-NEXT: port :top:u0 d in
-- CHECK-NEXT: port :top:u0 q out
-- CHECK-NEXT: port :top:u1 d in
-- CHECK-NEXT: port :top:u1 q out
-- CHECK-NEXT: port :top:u2 d in
-- CHECK-NEXT: port :top:u2 q out
-- CHECK-NEXT: process :top:u0:_p0
-- CHECK-NEXT: process :top:u1:_p0
-- CHECK-NEXT: process :top:u2:_p0
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:u0
-- CHECK-NEXT: scope :top:u1
-- CHECK-NEXT: scope :top:u2
-- CHECK-NEXT: signal :top w
-- CHECK-NEXT: signal :top x
-- CHECK-NEXT: signal :top y
-- CHECK-NEXT: signal :top z
-- CHECK-NEXT: signal :top:u0 g
-- CHECK-NEXT: signal :top:u0 i
-- CHECK-NEXT: signal :top:u0 p
-- CHECK-NEXT: signal :top:u0 ps
-- CHECK-NEXT: signal :top:u1 g
-- CHECK-NEXT: signal :top:u1 i
-- CHECK-NEXT: signal :top:u1 p
-- CHECK-NEXT: signal :top:u1 ps
-- CHECK-NEXT: signal :top:u2 g
-- CHECK-NEXT: signal :top:u2 i
-- CHECK-NEXT: signal :top:u2 p
-- CHECK-NEXT: signal :top:u2 ps
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (w : natural := 2; name : string := "c"; delay : time := 1 ns; neg : integer := -3);
  port (d : in bit_vector(w - 1 downto 0); q : out bit_vector);
end entity;
architecture a of cell is
  type pair_t is record
    lo, hi : bit;
  end record;
  type grid_t is array (0 to 1, 3 downto 0) of bit;
  type pairs_t is array (1 to 2) of pair_t;
  signal p : pair_t;
  signal g : grid_t;
  signal ps : pairs_t;
  signal i : integer range 0 to 3;
begin
  q <= d;
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal w, x, y, z : bit_vector(1 downto 0);
begin
  u0 : entity work.cell port map (d => x, q => y);
  u1 : entity work.cell port map (d => x, q => z);
  u2 : entity work.cell generic map (name => "say ""hi""", delay => 2 us) port map (d => x, q => w);
end architecture;
