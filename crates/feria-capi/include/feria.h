/*
 * feria.h — interface C de feria (jours fériés et jours ouvrés multi-pays).
 *
 * Licence : MIT OR Apache-2.0 (voir LICENSE-MIT / LICENSE-APACHE).
 * Version de l'API : 0.1.0
 *
 * Conventions :
 *  - codes de statut : 0 = succès, négatif = erreur (enum feria_status) ;
 *  - les pointeurs NULL sont refusés avec FERIA_NULL_POINTER ;
 *  - aucune panique Rust ne traverse la frontière C (FERIA_PANIC) ;
 *  - chaînes UTF-8 terminées par NUL ; feria_holiday_name suit la
 *    convention snprintf (troncature sûre, longueur totale dans out_len).
 */
#ifndef FERIA_H
#define FERIA_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum feria_status {
    FERIA_OK = 0,
    FERIA_NULL_POINTER = -1,
    FERIA_INVALID_DATE = -2,
    FERIA_DATE_OUT_OF_RANGE = -3,
    FERIA_UNKNOWN_COUNTRY = -4,
    FERIA_PANIC = -5,
    FERIA_INDEX_OUT_OF_RANGE = -6
} feria_status;

typedef enum feria_country {
    FERIA_COUNTRY_FRANCE = 0,
    FERIA_COUNTRY_GERMANY = 1,
    FERIA_COUNTRY_UNITED_STATES = 2,
    FERIA_COUNTRY_UNITED_KINGDOM = 3,
    FERIA_COUNTRY_SPAIN = 4,
    FERIA_COUNTRY_ITALY = 5,
    FERIA_COUNTRY_BELGIUM = 6
} feria_country;

/* Type opaque : cree par feria_calendar_new, libere par feria_calendar_free. */
typedef struct FeriaCalendar FeriaCalendar;

FeriaCalendar *feria_calendar_new(uint32_t country, int32_t *out_status);
void feria_calendar_free(FeriaCalendar *cal);

int32_t feria_is_holiday(const FeriaCalendar *cal, int32_t year, uint8_t month,
                         uint8_t day, int32_t *out_is_holiday);
int32_t feria_is_business_day(const FeriaCalendar *cal, int32_t year,
                              uint8_t month, uint8_t day,
                              int32_t *out_is_business);
int32_t feria_next_business_day(const FeriaCalendar *cal, int32_t year,
                                uint8_t month, uint8_t day, int32_t *out_year,
                                uint8_t *out_month, uint8_t *out_day);
int32_t feria_previous_business_day(const FeriaCalendar *cal, int32_t year,
                                    uint8_t month, uint8_t day,
                                    int32_t *out_year, uint8_t *out_month,
                                    uint8_t *out_day);
int32_t feria_add_business_days(const FeriaCalendar *cal, int32_t year,
                                uint8_t month, uint8_t day, int64_t days,
                                int32_t *out_year, uint8_t *out_month,
                                uint8_t *out_day);
int32_t feria_business_days_between(const FeriaCalendar *cal,
                                    int32_t start_year, uint8_t start_month,
                                    uint8_t start_day, int32_t end_year,
                                    uint8_t end_month, uint8_t end_day,
                                    int64_t *out_days);
int32_t feria_holiday_count(const FeriaCalendar *cal, int32_t year,
                            int32_t *out_count);
int32_t feria_holiday_name(const FeriaCalendar *cal, int32_t year,
                           uint32_t index, char *buffer, size_t capacity,
                           size_t *out_len);

#ifdef __cplusplus
}
#endif

#endif /* FERIA_H */
