# CUDA/UVM user ABI is independent of the GSP firmware wire protocol.
NV_RS_UVM_ABI ?= $(firstword $(subst ., ,$(shell modinfo -k $(KERNELRELEASE) -F version nvidia-uvm 2>/dev/null)))
