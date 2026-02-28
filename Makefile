# Variables de compilación
CC = gcc
CFLAGS = -I./include -Wall -Wextra
SRC = src/kernel.c
OBJ = build/kernel.o
TARGET = build/SantosOS.bin

# Regla principal
all: $(TARGET)

$(TARGET): $(SRC)
	$(CC) $(CFLAGS) -c $(SRC) -o $(OBJ)
	@echo "Santos OS: Compilación terminada con éxito en $(OBJ)"

clean:
	rm -rf build/*
	@echo "Limpieza completada."
