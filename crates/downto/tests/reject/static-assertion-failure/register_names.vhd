package regmap is
  subtype reg_name is string(1 to 4);
  type name_list is array (natural range <>) of reg_name;
  function unique(names : name_list) return name_list;
  constant NAMES : name_list;
end package regmap;

package body regmap is
  function unique(names : name_list) return name_list is
  begin
    for i in names'range loop
      for j in names'range loop
        assert i = j or names(i) /= names(j)
          report "duplicate register name " & names(i) severity failure;
      end loop;
    end loop;
    return names;
  end function;

  constant NAMES : name_list := unique((
    "CTRL", "STAT", "DATA", "IRQE",
    "IRQS", "BAUD", "STAT", "FIFO"));
end package body regmap;

use work.regmap.all;

entity reg_index is
  port (
    sel  : in  natural range 0 to 7;
    name : out reg_name
  );
end entity reg_index;

architecture rtl of reg_index is
begin
  name <= NAMES(sel);
end architecture rtl;

use work.regmap.all;

entity reg_top is
end entity reg_top;

architecture sim of reg_top is
  signal n : reg_name;
begin
  u : entity work.reg_index port map (sel => 0, name => n);
end architecture sim;
