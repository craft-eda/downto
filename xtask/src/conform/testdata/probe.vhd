library ieee;
use ieee.std_logic_1164.all;
use work.gen_pkg.all;

entity conform_probe_3 is
end entity conform_probe_3;

architecture probe of conform_probe_3 is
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
    constant width : conform_s1 := << constant .conform_wrap.conform_dut.lane(0).unit.width : conform_s1 >>;
    subtype conform_s2 is shifter_kind;
    constant kind : conform_s2 := << constant .conform_wrap.conform_dut.lane(0).unit.kind : conform_s2 >>;
    subtype conform_s3 is natural range 0 to 7;
    constant pipeline : conform_s3 := << constant .conform_wrap.conform_dut.lane(0).unit.pipeline : conform_s3 >>;
    subtype conform_s4 is std_ulogic_vector(WIDTH - 1 downto 0);
    constant mask : conform_s4 := << constant .conform_wrap.conform_dut.lane(0).unit.mask : conform_s4 >>;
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
    subtype conform_s5 is std_ulogic_vector(WIDTH - 1 downto 0);
    constant fill : conform_s5 := << constant .conform_wrap.conform_dut.lane(0).unit.fill : conform_s5 >>;
    subtype conform_s6 is string;
    constant \Odd;name\ : conform_s6 := << constant .conform_wrap.conform_dut.lane(0).unit.\Odd;name\ : conform_s6 >>;
  begin
    assert false report "conform-generic :lane_array:lane(0):unit width " & conform_s1'image(width) severity note;
    assert false report "conform-generic :lane_array:lane(0):unit kind " & conform_s2'image(kind) severity note;
    assert false report "conform-generic :lane_array:lane(0):unit mask " & conform_str4(mask) severity note;
  end block conform_b;
end architecture probe;
