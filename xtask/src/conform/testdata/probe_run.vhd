package ext_pkg is
  type ext_t is (\Ext\, plain);
end package ext_pkg;

library ieee; use ieee.std_logic_1164.all; use work.ext_pkg.all;
entity leaf is
  generic (W : positive := 2; K : natural range 0 to W := 1;
           V : std_logic_vector(W - 1 downto 0) := (others => '1');
           S : string := "hi"; T : time := 3 ns; Q : std_ulogic := 'Z';
           E : ext_t := \Ext\; Z : string := (nul, 'a'); R : real := 1.5);
  port (a : in std_logic_vector(W - 1 downto 0); y : out std_logic);
end entity leaf;

architecture rtl of leaf is
begin
  y <= a(0);
end architecture rtl;

library ieee; use ieee.std_logic_1164.all;
entity top is
  generic (N : positive := 4);
  port (clk : in bit; d : in bit_vector(N - 1 downto 0); o : out std_logic);
end entity top;

architecture rtl of top is
begin
  u : entity work.leaf generic map (W => N) port map (a => (others => '0'), y => o);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use work.ext_pkg.all;

entity conform_probe_1 is
end entity conform_probe_1;

architecture probe of conform_probe_1 is
  function conform_char(s : string) return character is
  begin
    if s'length /= 3 or s(s'left) /= ''' then
      return nul;
    elsif s'ascending then
      return s(s'left + 1);
    else
      return s(s'left - 1);
    end if;
  end function conform_char;
begin
  conform_b : block
    subtype conform_s1 is positive;
    constant w : conform_s1 := << constant .conform_wrap.conform_dut.u.w : conform_s1 >>;
    subtype conform_s2 is natural range 0 to W;
    constant k : conform_s2 := << constant .conform_wrap.conform_dut.u.k : conform_s2 >>;
    subtype conform_s3 is std_logic_vector(W - 1 downto 0);
    constant v : conform_s3 := << constant .conform_wrap.conform_dut.u.v : conform_s3 >>;
    function conform_str3(conform_v : conform_s3) return string is
      subtype conform_e is conform_s3'element;
      variable conform_r : string(1 to conform_v'length);
      variable conform_j : natural := 0;
    begin
      for conform_i in conform_v'range loop
        conform_j := conform_j + 1;
        conform_r(conform_j) := conform_char(conform_e'image(conform_v(conform_i)));
        if conform_r(conform_j) = nul then
          return "?";
        end if;
      end loop;
      return '"' & conform_r & '"';
    end function conform_str3;
    subtype conform_s4 is string;
    constant s : conform_s4 := << constant .conform_wrap.conform_dut.u.s : conform_s4 >>;
    function conform_str4(conform_v : conform_s4) return string is
      subtype conform_e is conform_s4'element;
      variable conform_r : string(1 to conform_v'length);
      variable conform_j : natural := 0;
    begin
      for conform_i in conform_v'range loop
        conform_j := conform_j + 1;
        conform_r(conform_j) := conform_char(conform_e'image(conform_v(conform_i)));
        if conform_r(conform_j) = nul then
          return "?";
        end if;
      end loop;
      return '"' & conform_r & '"';
    end function conform_str4;
    subtype conform_s5 is time;
    constant t : conform_s5 := << constant .conform_wrap.conform_dut.u.t : conform_s5 >>;
    subtype conform_s6 is std_ulogic;
    constant q : conform_s6 := << constant .conform_wrap.conform_dut.u.q : conform_s6 >>;
    subtype conform_s7 is ext_t;
    constant e : conform_s7 := << constant .conform_wrap.conform_dut.u.e : conform_s7 >>;
    subtype conform_s8 is string;
    constant z : conform_s8 := << constant .conform_wrap.conform_dut.u.z : conform_s8 >>;
    function conform_str8(conform_v : conform_s8) return string is
      subtype conform_e is conform_s8'element;
      variable conform_r : string(1 to conform_v'length);
      variable conform_j : natural := 0;
    begin
      for conform_i in conform_v'range loop
        conform_j := conform_j + 1;
        conform_r(conform_j) := conform_char(conform_e'image(conform_v(conform_i)));
        if conform_r(conform_j) = nul then
          return "?";
        end if;
      end loop;
      return '"' & conform_r & '"';
    end function conform_str8;
    subtype conform_s9 is real;
    constant r : conform_s9 := << constant .conform_wrap.conform_dut.u.r : conform_s9 >>;
  begin
    assert false report "conform-generic :top:u w " & conform_s1'image(w) severity note;
    assert false report "conform-generic :top:u k " & conform_s2'image(k) severity note;
    assert false report "conform-generic :top:u v " & conform_str3(v) severity note;
    assert false report "conform-generic :top:u s " & conform_str4(s) severity note;
    assert false report "conform-generic :top:u t " & conform_s5'image(t) severity note;
    assert false report "conform-generic :top:u q " & conform_s6'image(q) severity note;
    assert false report "conform-generic :top:u e " & conform_s7'image(e) severity note;
    assert false report "conform-generic :top:u z " & conform_str8(z) severity note;
  end block conform_b;
end architecture probe;

library ieee;
use ieee.std_logic_1164.all;

entity conform_wrap is
end entity conform_wrap;

architecture probe of conform_wrap is
  constant n : positive := 5;
  signal clk : bit;
  signal d : bit_vector(N - 1 downto 0);
  signal o : std_logic;
begin
  conform_dut : entity work.top(rtl)
    generic map (n => n)
    port map (clk => clk, d => d, o => o);
  conform_p1 : entity work.conform_probe_1;
end architecture probe;
