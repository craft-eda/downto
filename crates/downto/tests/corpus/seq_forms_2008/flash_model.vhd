-- Behavioural model of a small serial NOR flash: write enable latch,
-- status register, JEDEC identification, read, fast read, page program and
-- sector erase with a busy time.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library seq_lib;
use seq_lib.flash_pkg.all;

entity flash_model is
  generic (
    SIZE         : positive := 16384;
    PROGRAM_TIME : time     := 2 us;
    ERASE_TIME   : time     := 5 us);
  port (
    sclk, cs_n, mosi : in  std_ulogic;
    miso             : out std_ulogic := 'Z';
    commands         : out natural    := 0);
end entity flash_model;

architecture behaviour of flash_model is
begin
  serve : process is
    type memory_t is array (0 to SIZE - 1) of byte_t;
    variable mem        : memory_t := (others => x"FF");
    variable wel        : boolean  := false;
    variable busy_until : time     := 0 ns;
    variable op, b      : byte_t;
    variable aborted    : boolean;
    variable address    : natural;
    variable served     : natural  := 0;

    impure function status return byte_t is
      variable s : byte_t := (others => '0');
    begin
      s(0) := '1' when now < busy_until else '0';
      s(1) := '1' when wel else '0';
      return s;
    end function status;

    procedure get_byte (variable v : out byte_t; variable stop : out boolean) is
    begin
      stop := false;
      for i in 7 downto 0 loop
        wait until rising_edge(sclk) or cs_n = '1';
        if cs_n = '1' then
          stop := true;
          return;
        end if;
        v(i) := mosi;
      end loop;
    end procedure get_byte;

    procedure put_byte (constant v : in byte_t; variable stop : out boolean) is
    begin
      stop := false;
      for i in 7 downto 0 loop
        wait until falling_edge(sclk) or cs_n = '1';
        if cs_n = '1' then
          stop := true;
          return;
        end if;
        miso <= v(i);
      end loop;
    end procedure put_byte;

    procedure get_address (variable a : out natural; variable stop : out boolean) is
      variable acc : unsigned(23 downto 0);
    begin
      for k in 2 downto 0 loop
        get_byte(b, stop);
        if stop then
          return;
        end if;
        acc(8 * k + 7 downto 8 * k) := unsigned(b);
      end loop;
      a := to_integer(acc) mod SIZE;
    end procedure get_address;
  begin
    wait until cs_n = '0';
    get_byte(op, aborted);
    if not aborted then
      served := served + 1;
      commands <= served;
      if now < busy_until and command_of(op) /= cmd_rdsr then
        report "flash: command " & to_hstring(op) & " while busy ignored" severity warning;
      elsif command_of(op) = cmd_wren then
        wel := true;
      elsif command_of(op) = cmd_rdsr then
        loop
          put_byte(status, aborted);
          exit when aborted;
        end loop;
      elsif command_of(op) = cmd_rdid then
        for k in 2 downto 0 loop
          put_byte(JEDEC_ID(8 * k + 7 downto 8 * k), aborted);
          exit when aborted;
        end loop;
      elsif command_of(op) = cmd_read or command_of(op) = cmd_fast_read then
        get_address(address, aborted);
        if not aborted and command_of(op) = cmd_fast_read then
          get_byte(b, aborted);            -- dummy byte
        end if;
        while not aborted loop
          put_byte(mem(address), aborted);
          address := (address + 1) mod SIZE;
        end loop;
      elsif command_of(op) = cmd_pp and wel then
        get_address(address, aborted);
        while not aborted loop
          get_byte(b, aborted);
          exit when aborted;
          mem(address) := mem(address) and b;   -- programming only clears bits
          address := address - address mod PAGE + (address + 1) mod PAGE;
        end loop;
        wel        := false;
        busy_until := now + PROGRAM_TIME;
      elsif command_of(op) = cmd_se and wel then
        get_address(address, aborted);
        address := address - address mod SECTOR;
        for i in address to address + SECTOR - 1 loop
          mem(i) := x"FF";
        end loop;
        wel        := false;
        busy_until := now + ERASE_TIME;
      else
        report "flash: opcode " & to_hstring(op) & " rejected" severity note;
      end if;
    end if;
    if cs_n = '0' then
      wait until cs_n = '1';
    end if;
    miso <= 'Z';
  end process serve;
end architecture behaviour;
