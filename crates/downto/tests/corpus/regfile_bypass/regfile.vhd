-- Register file with READ_PORTS combinational read ports and WRITE_PORTS
-- write ports. Register zero reads as zero when ZERO_REG is set. With
-- BYPASS, a read returns the data being written in the same cycle.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library core_lib;
use core_lib.regfile_pkg.all;

entity regfile is
  generic (
    READ_PORTS  : positive := 2;
    WRITE_PORTS : positive := 1;
    BYPASS      : boolean  := true;
    ZERO_REG    : boolean  := true
  );
  port (
    clk     : in  std_ulogic;
    rd_req  : in  read_req_array(0 to READ_PORTS - 1);
    rd_data : out word_array(0 to READ_PORTS - 1);
    wr_req  : in  write_req_array(0 to WRITE_PORTS - 1)
  );
end entity regfile;

architecture rtl of regfile is
  type reg_array is array (reg_t) of word_t;
  signal regs : reg_array := (others => (others => '0'));
begin
  write_side : process (clk) is
  begin
    if rising_edge(clk) then
      -- Later ports override earlier ones.
      for i in wr_req'range loop
        if wr_req(i).en = '1' then
          regs(wr_req(i).addr) <= wr_req(i).data;
        end if;
      end loop;
    end if;
  end process write_side;

  gen_read : for p in rd_req'range generate
    read_one : process (all) is
      variable value : rd_data'element;
      variable w     : integer;
    begin
      value := regs(rd_req(p).addr);
      if BYPASS then
        w := winning_write(wr_req, rd_req(p).addr);
        if w >= 0 then
          value := wr_req(w).data;
        end if;
      end if;
      if ZERO_REG and rd_req(p).addr = 0 then
        value := (others => '0');
      end if;
      if rd_req(p).en = '0' then
        value := (others => '0');
      end if;
      rd_data(p) <= value;
    end process read_one;
  end generate gen_read;
end architecture rtl;
