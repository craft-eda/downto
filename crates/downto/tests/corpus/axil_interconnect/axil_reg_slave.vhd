-- AXI4-Lite subordinate with four 32-bit registers. The rtl architecture
-- honours byte strobes; the readonly architecture answers writes with
-- SLVERR and returns fixed identification words.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library axil_lib;
use axil_lib.axil_pkg.all;

entity axil_reg_slave is
  generic (
    ID          : natural := 0;
    WAIT_STATES : natural := 0
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    s_in  : in  m2s_t;
    s_out : out s2m_t
  );
end entity axil_reg_slave;

architecture rtl of axil_reg_slave is
  type regs_t is array (0 to 3) of data_t;
  signal regs    : regs_t;
  signal awready : std_ulogic := '0';
  signal arready : std_ulogic := '0';
  signal bvalid  : std_ulogic := '0';
  signal rvalid  : std_ulogic := '0';
  signal rdata   : data_t := (others => '0');
  signal delay   : natural range 0 to WAIT_STATES := 0;

  function reset_value(index : natural) return data_t is
  begin
    return std_ulogic_vector(to_unsigned(ID * 16#100# + index, 32));
  end function reset_value;

  function reg_index(addr : addr_t) return natural is
  begin
    return to_integer(unsigned(addr(3 downto 2)));
  end function reg_index;
begin
  s_out <= (awready => awready, wready => awready, bresp => RESP_OKAY, bvalid => bvalid,
            arready => arready, rdata => rdata, rresp => RESP_OKAY, rvalid => rvalid);

  regs_proc : process (clk) is
  begin
    if rising_edge(clk) then
      awready <= '0';
      arready <= '0';
      if rst = '1' then
        for i in regs'range loop
          regs(i) <= reset_value(i);
        end loop;
        bvalid <= '0';
        rvalid <= '0';
        delay  <= 0;
      else
        -- Write channel: address and data are accepted together.
        if awready = '1' then
          regs(reg_index(s_in.awaddr)) <= apply_strobe(regs(reg_index(s_in.awaddr)),
                                                      s_in.wdata, s_in.wstrb);
          bvalid <= '1';
        elsif bvalid = '1' then
          bvalid <= not s_in.bready;
        elsif s_in.awvalid = '1' and s_in.wvalid = '1' then
          if delay = WAIT_STATES then
            awready <= '1';
            delay   <= 0;
          else
            delay <= delay + 1;
          end if;
        end if;

        -- Read channel.
        if arready = '1' then
          rdata  <= regs(reg_index(s_in.araddr));
          rvalid <= '1';
        elsif rvalid = '1' then
          rvalid <= not s_in.rready;
        elsif s_in.arvalid = '1' then
          arready <= '1';
        end if;
      end if;
    end if;
  end process regs_proc;
end architecture rtl;

architecture readonly of axil_reg_slave is
  signal accept_w : std_ulogic := '0';
  signal accept_r : std_ulogic := '0';
  signal bvalid   : std_ulogic := '0';
  signal rvalid   : std_ulogic := '0';
  signal rdata    : data_t := (others => '0');
begin
  s_out.awready <= accept_w;
  s_out.wready  <= accept_w;
  s_out.bresp   <= RESP_SLVERR;
  s_out.bvalid  <= bvalid;
  s_out.arready <= accept_r;
  s_out.rdata   <= rdata;
  s_out.rresp   <= RESP_OKAY;
  s_out.rvalid  <= rvalid;

  respond : process (clk) is
    variable word : natural;
  begin
    if rising_edge(clk) then
      accept_w <= '0';
      accept_r <= '0';
      if rst = '1' then
        bvalid <= '0';
        rvalid <= '0';
      else
        if accept_w = '1' then
          bvalid <= '1';
        elsif bvalid = '1' and s_in.bready = '1' then
          bvalid <= '0';
        elsif bvalid = '0' and s_in.awvalid = '1' and s_in.wvalid = '1' then
          accept_w <= '1';
        end if;
        if accept_r = '1' then
          word  := to_integer(unsigned(s_in.araddr(3 downto 2)));
          rdata  <= x"CAFE" & std_ulogic_vector(to_unsigned(ID * 16 + word, 16));
          rvalid <= '1';
        elsif rvalid = '1' and s_in.rready = '1' then
          rvalid <= '0';
        elsif rvalid = '0' and s_in.arvalid = '1' then
          accept_r <= '1';
        end if;
      end if;
    end if;
  end process respond;
end architecture readonly;
