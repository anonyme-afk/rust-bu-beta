/*
 * formula_engine.h — interface C de formula-engine (feuille de calcul,
 * formules Excel, recalcul).
 *
 * Licence : MIT OR Apache-2.0 (voir LICENSE-MIT / LICENSE-APACHE).
 * Version de l'API : 0.1.0
 *
 * Conventions :
 *  - statuts : 0 = succès, négatif = erreur (enum formula_status) ;
 *  - indices de cellule 1-based (A1 = colonne 1, ligne 1) ;
 *  - chaînes UTF-8 terminées par NUL ; formula_sheet_get_text suit la
 *    convention snprintf (troncature sûre, longueur totale dans out_len) ;
 *  - aucune panique Rust ne traverse la frontière C (FORMULA_PANIC).
 */
#ifndef FORMULA_ENGINE_H
#define FORMULA_ENGINE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum formula_status {
    FORMULA_OK = 0,
    FORMULA_NULL_POINTER = -1,
    FORMULA_INVALID_CELL = -2,
    FORMULA_PARSE_ERROR = -3,
    FORMULA_CIRCULAR_REFERENCE = -4,
    FORMULA_PANIC = -5,
    FORMULA_NOT_A_NUMBER = -6,
    FORMULA_NOT_A_BOOLEAN = -7,
    FORMULA_NOT_TEXT = -8,
    FORMULA_INVALID_UTF8 = -9,
    FORMULA_INVALID_NUMBER = -10
} formula_status;

typedef enum formula_value_kind {
    FORMULA_KIND_EMPTY = 0,
    FORMULA_KIND_NUMBER = 1,
    FORMULA_KIND_TEXT = 2,
    FORMULA_KIND_BOOL = 3,
    FORMULA_KIND_ERROR = 4
} formula_value_kind;

typedef enum formula_error_code {
    FORMULA_ERR_NONE = 0,
    FORMULA_ERR_NULL = 1,
    FORMULA_ERR_DIV0 = 2,
    FORMULA_ERR_VALUE = 3,
    FORMULA_ERR_REF = 4,
    FORMULA_ERR_NAME = 5,
    FORMULA_ERR_NUM = 6,
    FORMULA_ERR_NA = 7
} formula_error_code;

/* Type opaque : cree par formula_sheet_new, libere par formula_sheet_free. */
typedef struct FormulaSheet FormulaSheet;

FormulaSheet *formula_sheet_new(const char *name, int32_t *out_status);
void formula_sheet_free(FormulaSheet *sheet);

int32_t formula_sheet_set_number(FormulaSheet *sheet, uint32_t col, uint32_t row,
                                 double value);
int32_t formula_sheet_set_text(FormulaSheet *sheet, uint32_t col, uint32_t row,
                               const char *text);
int32_t formula_sheet_set_bool(FormulaSheet *sheet, uint32_t col, uint32_t row,
                               int32_t value);
int32_t formula_sheet_set_formula(FormulaSheet *sheet, uint32_t col,
                                  uint32_t row, const char *formula,
                                  size_t *out_position);
int32_t formula_sheet_recalculate(FormulaSheet *sheet);

int32_t formula_sheet_get_kind(const FormulaSheet *sheet, uint32_t col,
                               uint32_t row, int32_t *out_kind);
int32_t formula_sheet_get_number(const FormulaSheet *sheet, uint32_t col,
                                 uint32_t row, double *out_value);
int32_t formula_sheet_get_bool(const FormulaSheet *sheet, uint32_t col,
                               uint32_t row, int32_t *out_value);
int32_t formula_sheet_get_error(const FormulaSheet *sheet, uint32_t col,
                                uint32_t row, int32_t *out_code);
int32_t formula_sheet_get_text(const FormulaSheet *sheet, uint32_t col,
                               uint32_t row, char *buffer, size_t capacity,
                               size_t *out_len);

#ifdef __cplusplus
}
#endif

#endif /* FORMULA_ENGINE_H */
