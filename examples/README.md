# snr8503x-hal/examples

This project contains binary  examples of how to use the hal
Each binary can be build with 

    > cargo build --release --bin <example>


### Flashing 

At the moment there is no support for probe-rs.
To be able to build and flash in one go a makefile is created, as a tempory solution for the lacking support.
Flashing can be done by setting the BINARY variable in the make file or on the command line:

    > BINARY=blinky make flash

### Install openocd

Flashing is done with the help of a special openocd build, which does contain support for the snr8503x chaip.

Install and build openocd (on linux):

    > cd /your/workspace/location
    > git clone https://github.com/andrewthecat/openocd-snr8503
    > cd openocd-snr8503 
    > ./bootstrap
    > ./configure
    > make

Install the make tool for your platform:

Edit the Makefile in examples/Makefile, OPENOCD_DIR settings.

Flashing works fine for me with the cheap pico-probe tool. The pin CS can be left unconnected.
For a pico-probe the setting for OPENOCD_INTERFACE is fine. For different probe one has to change this setting.

### First time flashing.

First time flashing of the snr8503 is a challenge.
The default firmware of the board will disable the debug interface, just after reset
And the code is read and write protected.

The write protection can be bypassed by a  mass erase of the chip:

    > Edit file openocd-snr8503/tcl/target/snr8503x.cfg and set the adapter speed to 5
    > Keep the  board in reset with a resistor of about 1K, from ground to the led pin, with the D5 annotation
    > Repeat until mass erase is succesfull:
        > Keep the board in reset with the resistor and power cycle the board( led will stay on)
        > run make erase and release the reset at the almost the same time.
        > if hungry: 
            eat
        > if sleepy: 
            sleep        
         
    
For programming a binary in the chip the adaptor speed should be set to 100.

Each binary in this directory will keep the debug interface active, so programming should be easy. But it will disable the reset interface, to be able to control the onboard led.



